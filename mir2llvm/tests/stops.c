// Calls the functions of stops.mir: the case that its argument names, which has to end the process, or without one all that has to work.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

typedef struct {
  const void *ptr;
  size_t len;
  const void *node;
  uint64_t epoch;
} Lent;

size_t slice(const uint32_t *items, size_t len);
typedef struct {
  uint8_t value;
} Bool;
size_t invalid_bool(Bool value);
size_t flag(uint8_t value);
size_t flags(const uint8_t *items, size_t len);
size_t reference(const void *address);
size_t result_ref(const void *address);
#ifdef TEST_JNI
size_t from_c(uint8_t *, size_t);
static uint8_t written, valid = 1;
static const uint8_t *flag_address = &valid, *optional_address;
static const void *result_address;
void write_flags(uint8_t *items, size_t len) {
  if (len) items[len - 1] = written;
}
const uint8_t *read_flag(void) { return flag_address; }
const uint8_t *read_optional(void) { return optional_address; }
const void *read_result(void) { return result_address; }
void Java_stops_result_ref(void *, void *, int64_t, int64_t);
void Java_stops_flag(void *, void *, int64_t, int64_t);
void Java_stops_flags(void *, void *, int64_t, int64_t, int64_t);
void Java_stops_slice(void *, void *, int64_t, int64_t, int64_t);
void Java_stops_reference(void *, void *, int64_t, int64_t);
void Java_stops_invalid_bool(void *, void *, int64_t, int64_t);
#endif
size_t lent(Lent it);
size_t passed(Lent it);
uint32_t left(uint32_t high, uint32_t low, uint64_t amount);
uint32_t right(uint32_t high, uint32_t low, int32_t amount);
bool has_room(const void *heap, size_t size);
bool has_zeros(const void *heap, size_t size);
bool has_page(const void *heap, size_t size);
bool has_huge(const void *heap);

static int works(void) {
  const uint32_t items[4] = {0};
  if (slice(NULL, 0) != 0 || slice(items, 4) != 4 || slice(items, 0) != 0) return 1;
  if (result_ref(NULL) || result_ref(items)) return 13;
  const uint8_t bits[] = {0, 1, 0};
  if (flags(bits, 3) != 3 || flag(1) != 1 || reference(items) != 0) return 9;
#ifdef TEST_JNI
  size_t answer = 99;
  const intptr_t out = (intptr_t)&answer;
  Java_stops_result_ref(NULL, NULL, out, 0);
  if (answer != 0) return 14;
  uint8_t output[] = {1, 1};
  if (from_c(output, 2) || output[1] != 0) return 15;
  result_address = items;
  optional_address = &valid;
  if (from_c(output, 2)) return 16;
  Java_stops_slice(NULL, NULL, out, 0, 0);
  if (answer != 0) return 10;
  Java_stops_flags(NULL, NULL, out, (intptr_t)bits, 3);
  if (answer != 3) return 11;
  Java_stops_flag(NULL, NULL, out, 1);
  if (answer != 1) return 12;
#endif
  // None, C's own, one of a lender that has nothing there, and one that only a lender says.
  const Lent all[] = {{NULL, 0, NULL, 0}, {items, 4, NULL, 0}, {NULL, 0, items, 1}, {NULL, 4, items, 1}};
  for (size_t n = 0; n < sizeof all / sizeof *all; n++) {
    if (lent(all[n]) != all[n].len || passed(all[n]) != all[n].len) return 2;
  }
  if (left(1, 0x80000000, 1) != 3 || left(1, 2, 0) != 1 || left(1, 2, 31) != 0x80000001) return 3;
  if (right(1, 2, 1) != 0x80000001 || right(1, 2, 0) != 2 || right(1, 2, 31) != 2) return 4;
  // LLVM may not take an allocation that nothing needs as one that worked.
  if (has_room(items, UINT64_MAX) || has_zeros(items, UINT64_MAX)) return 5;
  // The runtime itself refuses that size. It asks C for this one, which no system has either.
  const size_t huge = (size_t)1 << 62;
  if (has_room(items, huge) || has_zeros(items, huge) || has_page(items, huge)) return 7;
  // LLVM sees more of a size that the MIR itself has.
  if (has_huge(items)) return 8;
  if (!has_room(items, 8) || !has_zeros(items, 8) || !has_page(items, 4096)) return 6;
  return 0;
}

int main(int count, char **words) {
  if (count < 2) return works();
  const char *name = words[1];
  const Lent missing = {NULL, 4, NULL, 0};
  if (strcmp(name, "slice") == 0) slice(NULL, 4);
  if (strcmp(name, "invalid_bool") == 0) invalid_bool((Bool){2});
  const uint8_t bad[] = {0, 1, 2};
  alignas(8) uint8_t storage[16] = {0};
  const void *odd = storage + 1;
  if (strcmp(name, "bad-bit") == 0) flag(2);
  if (strcmp(name, "bad-element") == 0) flags(bad, 3);
  if (strcmp(name, "misaligned-slice") == 0) slice(odd, 1);
  const size_t oversized = INTPTR_MAX / sizeof(uint32_t) + 1;
  if (strcmp(name, "oversized-slice") == 0) slice((const void *)storage, oversized);
  if (strcmp(name, "misaligned-result") == 0) result_ref(odd);
  if (strcmp(name, "null-ref") == 0) reference(NULL);
  if (strcmp(name, "misaligned-ref") == 0) reference(odd);
#ifdef TEST_JNI
  size_t answer = 0;
  const intptr_t out = (intptr_t)&answer;
  if (strcmp(name, "jni-oversized-slice") == 0) Java_stops_slice(NULL, NULL, out, (intptr_t)storage, oversized);
  if (strcmp(name, "jni-misaligned-result") == 0) Java_stops_result_ref(NULL, NULL, out, (intptr_t)odd);
  if (strcmp(name, "written-element") == 0) written = 2;
  if (strcmp(name, "returned-null") == 0) flag_address = NULL;
  if (strcmp(name, "returned-flag") == 0) flag_address = bad + 2;
  if (strcmp(name, "returned-optional") == 0) optional_address = bad + 2;
  if (strcmp(name, "returned-result") == 0) result_address = odd;
  if (written || strncmp(name, "returned-", 9) == 0) from_c(storage, sizeof storage);
  if (strcmp(name, "jni-bit") == 0) Java_stops_flag(NULL, NULL, out, 2);
  if (strcmp(name, "jni-element") == 0) Java_stops_flags(NULL, NULL, out, (intptr_t)bad, 3);
  if (strcmp(name, "jni-null-slice") == 0) Java_stops_slice(NULL, NULL, out, 0, 5);
  if (strcmp(name, "jni-misaligned-slice") == 0) Java_stops_slice(NULL, NULL, out, (intptr_t)odd, 1);
  if (strcmp(name, "jni-null-ref") == 0) Java_stops_reference(NULL, NULL, out, 0);
  if (strcmp(name, "jni-misaligned-ref") == 0) Java_stops_reference(NULL, NULL, out, (intptr_t)odd);
  if (strcmp(name, "jni-null-out") == 0) Java_stops_flag(NULL, NULL, 0, 1);
  if (strcmp(name, "jni-misaligned-out") == 0) Java_stops_flag(NULL, NULL, (intptr_t)odd, 1);
  if (strcmp(name, "jni-null-buffer") == 0) Java_stops_invalid_bool(NULL, NULL, out, 0);
  if (strcmp(name, "jni-bad-buffer") == 0) Java_stops_invalid_bool(NULL, NULL, out, (intptr_t)&bad[2]);
#endif
  if (strcmp(name, "lent") == 0) lent(missing);
  if (strcmp(name, "passed") == 0) passed(missing);
  if (strcmp(name, "left") == 0) left(1, 2, 32);
  // It is 0 once it has 32 bits.
  if (strcmp(name, "left-wide") == 0) left(1, 2, UINT64_C(1) << 32);
  if (strcmp(name, "right") == 0) right(1, 2, 32);
  if (strcmp(name, "right-negative") == 0) right(1, 2, -1);
  return 0;
}
