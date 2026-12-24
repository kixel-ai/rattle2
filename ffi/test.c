// Writes each kind of message through the C header, reads it back, and passes a frame through the cache.

#undef NDEBUG
#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "rattle2_moq.h"

static std_buf view(const char *text) {
	return (std_buf){.ptr = (const uint8_t *)text, .len = strlen(text)};
}

static void comes_back(rattle2_moq_Kind kind, rattle2_moq_Message message) {
	const rattle2_moq_Version version = RATTLE2_MOQ_VERSION_LITE07;
	std_buf bytes;
	rattle2_moq_EncodeError write_error;
	assert(rattle2_moq_write(version, message, &bytes, &write_error));
	rattle2_moq_Read read;
	rattle2_moq_ReadError read_error;
	std_buf lent = {.ptr = bytes.ptr, .len = bytes.len};
	assert(rattle2_moq_read(version, kind, lent, &read, &read_error));
	assert(read.consumed == bytes.len);
	assert(rattle2_moq_Message_eq(&read.message, &message));
	rattle2_moq_Read_free(&read);
	rattle2_moq_buf_free(bytes);
}

int main(void) {
	comes_back(RATTLE2_MOQ_KIND_GROUP, (rattle2_moq_Message){.tag = RATTLE2_MOQ_MESSAGE_GROUP, .group = {{1, UINT64_MAX, 2}}});
	comes_back(RATTLE2_MOQ_KIND_PROBE, (rattle2_moq_Message){.tag = RATTLE2_MOQ_MESSAGE_PROBE, .probe = {{{true, 5}, {false, 0}}}});
	comes_back(RATTLE2_MOQ_KIND_DATAGRAM,
		(rattle2_moq_Message){.tag = RATTLE2_MOQ_MESSAGE_DATAGRAM, .datagram = {{3, {false, 0}, 4, view("payload")}}});
	comes_back(RATTLE2_MOQ_KIND_AUTH_ERROR,
		(rattle2_moq_Message){.tag = RATTLE2_MOQ_MESSAGE_AUTH_ERROR, .auth_error = {{6, view("expired")}}});

	rattle2_moq_Read read;
	rattle2_moq_ReadError error;
	assert(!rattle2_moq_read(RATTLE2_MOQ_VERSION_LITE07, RATTLE2_MOQ_KIND_GROUP, view(""), &read, &error));
	assert(error.tag == RATTLE2_MOQ_READERROR_SHORT);

	std_status status = 0;
	rattle2_moq_Cache *cache = rattle2_moq_Cache_new(4096, 4, 1 << 20);
	rattle2_moq_TrackId *track = rattle2_moq_Cache_open(cache, &status);
	rattle2_moq_GroupId *group = rattle2_moq_Cache_begin(cache, track, &status);
	assert(rattle2_moq_Cache_push(cache, group, view("frame"), &status));
	std_buf chunk = rattle2_moq_Cache_chunk(cache, group, 0, &status);
	assert(chunk.len == 5 && memcmp(chunk.ptr, "frame", 5) == 0);
	rattle2_moq_buf_free(chunk);
	assert(status == 0);
	rattle2_moq_GroupId_free(group);
	rattle2_moq_TrackId_free(track);
	rattle2_moq_Cache_free(cache);
	puts("C agrees");
}
