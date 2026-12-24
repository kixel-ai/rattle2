// Calls the functions of small.mir, which no crate has like that.

#include <stdint.h>

uint32_t small_exclusive(uint32_t *left, uint32_t *right);

int main(void) {
  // Both pointers may lead to one number, as nothing in MIR says that they don't.
  uint32_t left = 0, right = 0;
  if (small_exclusive(&left, &right) != 1) return 1;
  if (small_exclusive(&left, &left) != 2) return 2;
  return 0;
}
