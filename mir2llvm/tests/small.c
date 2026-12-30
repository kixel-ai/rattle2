// Calls the functions of small.mir, which no crate has like that.

#include <stdint.h>

float small_constants(double *second);
uint32_t small_exclusive(uint32_t *left, uint32_t *right);
uint32_t small_steps(uint32_t count);
uint32_t small_through(_Bool is_other, uint32_t it);
uint32_t small_saturated(__int128 *left, __int128 *right, uint16_t any);

static int saturates(__int128 left, __int128 right, __int128 sum, __int128 difference) {
  small_saturated(&left, &right, 7);
  return left == sum && right == difference;
}

int main(void) {
  // Both pointers may lead to one number, as nothing in MIR says that they don't.
  uint32_t left = 0, right = 0;
  if (small_exclusive(&left, &right) != 1) return 1;
  if (small_exclusive(&left, &left) != 2) return 2;
  // The first turn opens a table of one type, and only then does the function name the other's.
  if (small_steps(1) != 3 || small_steps(3) != 13) return 3;
  // Each way of a `dyn` has a constant and a function of its own.
  if (small_through(0, 5) != 17 || small_through(1, 5) != 14) return 4;
  // What it leaves out had LLVM's `llc -O0` abort.
  const __int128 last = (__int128)(((unsigned __int128)1 << 127) - 1), first = -last - 1;
  if (!saturates(5, -7, -2, 12) || !saturates(last, 1, last, last - 1)) return 5;
  if (!saturates(first, -1, first, first + 1) || !saturates(last, -1, last - 1, last)) return 6;
  if (!saturates(first, 1, first + 1, first) || !saturates(0, first, first, last)) return 7;
  if (!saturates(-1, first, first, last) || !saturates(last, first, -1, last)) return 8;
  // A function that returns two constants, whose types LLVM writes with spaces in brackets.
  double second = 0;
  if (small_constants(&second) != 0x1.8p23f || second != 0x1.8p52) return 9;
  return 0;
}
