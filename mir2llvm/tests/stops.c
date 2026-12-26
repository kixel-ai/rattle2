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
size_t lent(Lent it);
size_t passed(Lent it);
uint32_t left(uint32_t high, uint32_t low, uint64_t amount);
uint32_t right(uint32_t high, uint32_t low, int32_t amount);
bool has_room(const void *heap, size_t size);
bool has_zeros(const void *heap, size_t size);

static int works(void) {
  const uint32_t items[4] = {0};
  if (slice(NULL, 0) != 0 || slice(items, 4) != 4 || slice(items, 0) != 0) return 1;
  // None, C's own, one of a lender that has nothing there, and one that only a lender says.
  const Lent all[] = {{NULL, 0, NULL, 0}, {items, 4, NULL, 0}, {NULL, 0, items, 1}, {NULL, 4, items, 1}};
  for (size_t n = 0; n < sizeof all / sizeof *all; n++) {
    if (lent(all[n]) != all[n].len || passed(all[n]) != all[n].len) return 2;
  }
  if (left(1, 0x80000000, 1) != 3 || left(1, 2, 0) != 1 || left(1, 2, 31) != 0x80000001) return 3;
  if (right(1, 2, 1) != 0x80000001 || right(1, 2, 0) != 2 || right(1, 2, 31) != 2) return 4;
  // LLVM may not take an allocation that nothing needs as one that worked.
  if (has_room(items, UINT64_MAX) || has_zeros(items, UINT64_MAX)) return 5;
  if (!has_room(items, 8) || !has_zeros(items, 8)) return 6;
  return 0;
}

int main(int count, char **words) {
  if (count < 2) return works();
  const char *name = words[1];
  const Lent missing = {NULL, 4, NULL, 0};
  if (strcmp(name, "slice") == 0) slice(NULL, 4);
  if (strcmp(name, "lent") == 0) lent(missing);
  if (strcmp(name, "passed") == 0) passed(missing);
  if (strcmp(name, "left") == 0) left(1, 2, 32);
  // It is 0 once it has 32 bits.
  if (strcmp(name, "left-wide") == 0) left(1, 2, UINT64_C(1) << 32);
  if (strcmp(name, "right") == 0) right(1, 2, 32);
  if (strcmp(name, "right-negative") == 0) right(1, 2, -1);
  return 0;
}
