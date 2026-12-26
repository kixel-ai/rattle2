// Calls the functions of small.mir, which no crate has like that.

#include <stdint.h>

uint32_t small_exclusive(uint32_t *left, uint32_t *right);
uint32_t small_steps(uint32_t count);
uint32_t small_through(_Bool is_other, uint32_t it);

int main(void) {
  // Both pointers may lead to one number, as nothing in MIR says that they don't.
  uint32_t left = 0, right = 0;
  if (small_exclusive(&left, &right) != 1) return 1;
  if (small_exclusive(&left, &left) != 2) return 2;
  // The first turn opens a table of one type, and only then does the function name the other's.
  if (small_steps(1) != 3 || small_steps(3) != 13) return 3;
  // Each way of a `dyn` has a constant and a function of its own.
  if (small_through(0, 5) != 17 || small_through(1, 5) != 14) return 4;
  return 0;
}
