// The functions of udp.c over io_uring, to see what a ring gains when nothing may use a buffer once a call has returned.
//
// It is udp.c itself, with a ring for its two system calls. Each thread has one, which it never frees.

#define _GNU_SOURCE
#include <liburing.h>
#include <errno.h>
#include <stdbool.h>
#include <stdlib.h>
#include <sys/socket.h>

static struct io_uring *get(void) {
	static __thread struct io_uring ring;
	static __thread bool is_ready;
	if (!is_ready) {
		int status = io_uring_queue_init(64, &ring, IORING_SETUP_SINGLE_ISSUER | IORING_SETUP_COOP_TASKRUN);
		if (status < 0) {
			errno = -status;
			return NULL;
		}
		is_ready = true;
	}
	return &ring;
}

// Does all of them in one system call, in order. The first that fails cancels those after it.
static int run(int socket, struct mmsghdr *all, unsigned count, unsigned flags, bool sends) {
	struct io_uring *ring = get();
	if (ring == NULL) {
		return -1;
	}
	for (unsigned i = 0; i < count; i++) {
		struct io_uring_sqe *it = io_uring_get_sqe(ring);
		if (sends) {
			io_uring_prep_sendmsg(it, socket, &all[i].msg_hdr, flags);
		} else {
			io_uring_prep_recvmsg(it, socket, &all[i].msg_hdr, flags);
		}
		io_uring_sqe_set_data64(it, i);
		if (i + 1 < count) {
			it->flags |= IOSQE_IO_LINK;
		}
	}
	int status = io_uring_submit_and_wait(ring, count);
	// The kernel may still use the buffers, so there is no way to return.
	if (status != (int)count) {
		abort();
	}
	unsigned done = 0;
	int error = 0;
	for (unsigned i = 0; i < count; i++) {
		struct io_uring_cqe *it;
		if (io_uring_wait_cqe(ring, &it) != 0) {
			abort();
		}
		if (it->res >= 0) {
			all[io_uring_cqe_get_data64(it)].msg_len = (unsigned)it->res;
			done++;
		} else if (it->res != -ECANCELED) {
			error = -it->res;
		}
		io_uring_cqe_seen(ring, it);
	}
	if (done == 0 && error != 0) {
		errno = error;
		return -1;
	}
	return (int)done;
}

#define sendmmsg(socket, all, count, flags) run(socket, all, count, flags, true)
#define recvmmsg(socket, all, count, flags, patience) run(socket, all, count, flags, false)
#define rattle2_udp_setup rattle2_ring_setup
#define rattle2_udp_send rattle2_ring_send
#define rattle2_udp_read_control rattle2_ring_read_control
#define rattle2_udp_receive rattle2_ring_receive
#include "../src/udp.c"
