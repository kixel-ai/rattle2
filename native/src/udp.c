// UDP in batches, with what `std` has no call for: `sendmmsg` and `recvmmsg`, segmentation offload both ways, and ECN.
//
// The caller owns every buffer. Nothing here keeps a pointer or any state, blocks, or trusts a length that it is given.
// Each function returns a count, or a negative `errno`. rattle/native_udp/src/lib.rt has their contracts, which are axioms.

#define _GNU_SOURCE
#include <errno.h>
#include <netinet/in.h>
#include <netinet/udp.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <sys/socket.h>

// How many entries one call takes. It leaves the rest to the next one.
#define BATCH 64
#define ECN 3

// One entry of a batch. `Entry` in Rattle and in Rust is the same.
struct entry {
	uint8_t address[16]; // An IPv4 one is mapped, as ::ffff:a.b.c.d.
	uint32_t start;      // Its place in the bytes.
	uint32_t len;
	uint16_t segment; // How long each datagram is that it is cut into, or 0 if it is one.
	uint16_t port;    // 0 for the peer that the socket is connected to.
	uint32_t ecn;
};
_Static_assert(sizeof(struct entry) == 32, "Entry has no padding");

union address {
	struct sockaddr_in v4;
	struct sockaddr_in6 v6;
};

// Room for both IP_TOS and IPV6_TCLASS on a dual-stack socket, plus UDP_GRO.
union control {
	char bytes[3 * CMSG_SPACE(sizeof(int))];
	struct cmsghdr align;
};

static const uint8_t mapped[12] = {[10] = 0xff, [11] = 0xff};

static bool fits(const struct entry *it, size_t length) {
	return it->start <= length && it->len <= length - it->start;
}

// C has no sum of a null pointer, not even with 0, and `bytes` may be null if there are none.
static void *place(const uint8_t *bytes, uint32_t start) {
	return bytes != NULL ? (void *)(bytes + start) : NULL;
}

static socklen_t write_address(const struct entry *it, bool is_v6, union address *to) {
	if (is_v6) {
		to->v6 = (struct sockaddr_in6){.sin6_family = AF_INET6, .sin6_port = htons(it->port)};
		memcpy(&to->v6.sin6_addr, it->address, 16);
		return sizeof(to->v6);
	}
	to->v4 = (struct sockaddr_in){.sin_family = AF_INET, .sin_port = htons(it->port)};
	memcpy(&to->v4.sin_addr, it->address + 12, 4);
	return sizeof(to->v4);
}

static void read_address(struct entry *it, const union address *from) {
	if (from->v6.sin6_family == AF_INET6) {
		memcpy(it->address, &from->v6.sin6_addr, 16);
		it->port = ntohs(from->v6.sin6_port);
	} else if (from->v4.sin_family == AF_INET) {
		memcpy(it->address, mapped, 12);
		memcpy(it->address + 12, &from->v4.sin_addr, 4);
		it->port = ntohs(from->v4.sin_port);
	}
}

static size_t put(union control *to, size_t at, int level, int type, const void *value, size_t size) {
	struct cmsghdr *it = (struct cmsghdr *)(to->bytes + at);
	it->cmsg_level = level;
	it->cmsg_type = type;
	it->cmsg_len = CMSG_LEN(size);
	memcpy(CMSG_DATA(it), value, size);
	return at + CMSG_SPACE(size);
}

// Asks for the ECN bits of what comes, and for runs of datagrams in one piece if `coalesces`.
int32_t snek_udp_setup(int32_t socket, bool is_v6, bool coalesces) {
	int on = 1, gro = coalesces;
	if (setsockopt(socket, IPPROTO_IP, IP_RECVTOS, &on, sizeof(on)) != 0 ||
	    (is_v6 && setsockopt(socket, IPPROTO_IPV6, IPV6_RECVTCLASS, &on, sizeof(on)) != 0) ||
	    setsockopt(socket, IPPROTO_UDP, UDP_GRO, &gro, sizeof(gro)) != 0) {
		return -errno;
	}
	return 0;
}

// Sends the first entries, up to one that would have to wait or fails. It returns an error only if that is the first.
int32_t snek_udp_send(int32_t socket, bool is_v6, const struct entry *entries, size_t count, const uint8_t *bytes,
			 size_t length) {
	struct mmsghdr messages[BATCH];
	struct iovec pieces[BATCH];
	union address addresses[BATCH];
	union control controls[BATCH];
	bool got_peer = false;
	bool connected_v4 = !is_v6;
	if (count > BATCH) {
		count = BATCH;
	}
	for (size_t i = 0; i < count; i++) {
		const struct entry *it = &entries[i];
		if (!fits(it, length) || it->ecn > ECN) {
			return -EINVAL;
		}
		pieces[i] = (struct iovec){place(bytes, it->start), it->len};
		struct msghdr *message = &messages[i].msg_hdr;
		*message = (struct msghdr){.msg_iov = &pieces[i], .msg_iovlen = 1};
		if (it->port != 0) {
			message->msg_name = &addresses[i];
			message->msg_namelen = write_address(it, is_v6, &addresses[i]);
		} else if (is_v6 && !got_peer) {
			// The entry's address is unused. Look up the connected peer once per batch.
			union address peer = {0};
			socklen_t peer_len = sizeof(peer);
			if (getpeername(socket, (struct sockaddr *)&peer, &peer_len) != 0) {
				// Preserve the prefix that sendmmsg can still send.
				if (i == 0) {
					return -errno;
				}
				count = i;
				break;
			}
			connected_v4 = peer.v4.sin_family == AF_INET ||
				       (peer.v6.sin6_family == AF_INET6 && IN6_IS_ADDR_V4MAPPED(&peer.v6.sin6_addr));
			got_peer = true;
		}
		// Linux takes an IPv4 packet's bits from IP_TOS, on an IPv6 socket too.
		int ecn = (int)it->ecn;
		// The kernel copies the padding after each value too.
		memset(&controls[i], 0, sizeof(controls[i]));
		bool is_v4 = it->port == 0 ? connected_v4 : !is_v6 || memcmp(it->address, mapped, 12) == 0;
		size_t used = is_v4 ? put(&controls[i], 0, IPPROTO_IP, IP_TOS, &ecn, sizeof(ecn))
				    : put(&controls[i], 0, IPPROTO_IPV6, IPV6_TCLASS, &ecn, sizeof(ecn));
		if (it->segment != 0 && it->segment < it->len) {
			used = put(&controls[i], used, IPPROTO_UDP, UDP_SEGMENT, &it->segment, sizeof(it->segment));
		}
		message->msg_control = &controls[i];
		message->msg_controllen = used;
	}
	int sent = sendmmsg(socket, messages, (unsigned)count, MSG_DONTWAIT | MSG_NOSIGNAL);
	return sent < 0 ? -errno : sent;
}

// Whether it has a value of so many bytes.
static bool holds(const struct cmsghdr *it, size_t size) {
	return it->cmsg_len >= CMSG_LEN(size);
}

// Takes the ECN bits and the segments' size from what came with a message, and skips a value that is too short.
// Only the tests call it from outside.
void snek_udp_read_control(struct entry *it, struct msghdr *message) {
	// Without the segment size a GRO run could be mistaken for one datagram.
	if (message->msg_flags & MSG_CTRUNC) {
		it->len = 0;
		return;
	}
	for (struct cmsghdr *at = CMSG_FIRSTHDR(message); at != NULL; at = CMSG_NXTHDR(message, at)) {
		if (at->cmsg_level == IPPROTO_IP && at->cmsg_type == IP_TOS && holds(at, 1)) {
			it->ecn = *CMSG_DATA(at) & ECN;
		} else if (at->cmsg_level == IPPROTO_IPV6 && at->cmsg_type == IPV6_TCLASS && holds(at, sizeof(int))) {
			int class;
			memcpy(&class, CMSG_DATA(at), sizeof(class));
			it->ecn = (uint32_t)class & ECN;
		} else if (at->cmsg_level == IPPROTO_UDP && at->cmsg_type == UDP_GRO) {
			if (!holds(at, sizeof(int))) {
				it->len = 0;
				continue;
			}
			// Linux gives an `int` here (`udp_cmsg_recv`), though it takes a `uint16_t` for UDP_SEGMENT.
			int size;
			memcpy(&size, CMSG_DATA(at), sizeof(size));
			if (size < 0 || size > UINT16_MAX) {
				it->len = 0;
				continue;
			}
			it->segment = (uint16_t)size;
		}
	}
}

// Fills the first entries, each up to its `len`, with what has already come. An entry that is too short for a datagram
// loses its end, and says so with a `len` of 0. Missing or invalid segment metadata also gives 0.
int32_t snek_udp_receive(int32_t socket, struct entry *entries, size_t count, uint8_t *bytes, size_t length) {
	struct mmsghdr messages[BATCH];
	struct iovec pieces[BATCH];
	union address addresses[BATCH];
	union control controls[BATCH];
	if (count > BATCH) {
		count = BATCH;
	}
	for (size_t i = 0; i < count; i++) {
		if (!fits(&entries[i], length)) {
			return -EINVAL;
		}
		addresses[i] = (union address){0};
		memset(&controls[i], 0, sizeof(controls[i]));
		pieces[i] = (struct iovec){place(bytes, entries[i].start), entries[i].len};
		messages[i].msg_hdr = (struct msghdr){
		    .msg_name = &addresses[i],
		    .msg_namelen = sizeof(addresses[i]),
		    .msg_iov = &pieces[i],
		    .msg_iovlen = 1,
		    .msg_control = &controls[i],
		    .msg_controllen = sizeof(controls[i]),
		};
	}
	int received = recvmmsg(socket, messages, (unsigned)count, MSG_DONTWAIT, NULL);
	if (received < 0) {
		return -errno;
	}
	for (int i = 0; i < received; i++) {
		struct entry *it = &entries[i];
		struct msghdr *message = &messages[i].msg_hdr;
		*it = (struct entry){.start = it->start, .len = message->msg_flags & MSG_TRUNC ? 0 : messages[i].msg_len};
		read_address(it, &addresses[i]);
		snek_udp_read_control(it, message);
	}
	return received;
}
