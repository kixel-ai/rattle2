// Calls functions of a crate with the inputs that Rattle's interpreter had, and compares what each gives with its answers.
// `platforms.rs` adds these texts and `main`.

#include "system.h"

// Of counted.c.
extern long blocks;

// How `mir2llvm` passes a `&[u8]` to an export that isn't C's.
struct bytes {
  const uint8_t *start;
  uint64_t size;
};

static int failures;

static void fails(const char *name, const char *how, unsigned line) {
  char digits[11] = "";
  char *at = digits + sizeof digits - 1;
  for (; line != 0; line /= 10) *--at = (char)('0' + line % 10);
  failures += 1;
  puts(name), puts(how), puts(at);
}

static uint8_t nibble(char it) { return (uint8_t)(it <= '9' ? it - '0' : it - 'a' + 10); }

// Each line has an input as hexadecimal digits, a space, and the answer as decimal digits. What else it has is for other tests.
static void compare(const char *name, uint64_t (*function)(const struct bytes *), const char *it) {
  static uint8_t room[1 << 16];
  if (*it == 0) return fails(name, "no cases", 0);
  for (unsigned line = 1; *it != 0; line += 1) {
    struct bytes bytes = {room, 0};
    for (; *it != ' '; it += 2) {
      if (bytes.size == sizeof room) return fails(name, "the input is too large", line);
      room[bytes.size++] = (uint8_t)(nibble(it[0]) << 4 | nibble(it[1]));
    }
    it += 1;
    if (*it < '0' || *it > '9') return fails(name, "no answer", line);
    uint64_t expected = 0;
    for (; *it >= '0' && *it <= '9'; it += 1) expected = 10 * expected + (uint64_t)(*it - '0');
    while (*it++ != '\n') {
    }
    long before = blocks;
    if (function(&bytes) != expected) return fails(name, "differs from the interpreter", line);
    if (blocks == before) continue;
    // A static may keep what its first use made, but not another block for the second.
    before = blocks;
    if (function(&bytes) != expected) return fails(name, "differs the second time", line);
    if (blocks != before) return fails(name, "leaks a block", line);
  }
}
