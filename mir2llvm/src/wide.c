// What LLVM calls for a number of 128 bits: a division, and a float of one. Most systems leave that to a library of each compiler, which
// a build for another system lacks. A library gets this file if its code has such a number.

#include <stdint.h>

typedef unsigned __int128 wide;

// Nothing here calls these, and only LLVM's last step adds the calls.
#ifndef LLVM_CALLS
#define LLVM_CALLS __attribute__((used)) static
#endif

// ---- Division

// One digit of 64 bits of a quotient, for a divisor whose highest bit is set, and high < by. It estimates each half of the digit by
// the divisor's upper half, which is never too small and at most 2 too large.
static uint64_t digit(uint64_t high, uint64_t low, uint64_t by, uint64_t *rest) {
#ifdef __x86_64__
  uint64_t whole;
  __asm__("divq %4" : "=a"(whole), "=d"(*rest) : "a"(low), "d"(high), "r"(by) : "cc");
  return whole;
#else
  const uint64_t half = (uint64_t)1 << 32;
  uint64_t result = 0;
  for (int shift = 32; shift >= 0; shift -= 32) {
    uint64_t next = (low >> shift) % half, estimate = high / (by / half), left = high % (by / half);
    while (estimate >= half || estimate * (by % half) > left * half + next) {
      estimate -= 1, left += by / half;
      if (left >= half) break;
    }
    high = high * half + next - estimate * by;
    result = result * half + estimate;
  }
  *rest = high;
  return result;
#endif
}

static wide divide(wide of, wide by, wide *rest) {
  uint64_t high = (uint64_t)(of >> 64), low = (uint64_t)of, by_high = (uint64_t)(by >> 64), by_low = (uint64_t)by;
  if (by > of) return *rest = of, 0;
  if (high == 0) return *rest = low % by_low, low / by_low;
  if (by_high == 0) {
    int shift = __builtin_clzll(by_low);
    uint64_t left = high % by_low;
    if (shift != 0) left = left << shift | low >> (64 - shift);
    uint64_t result = digit(left, low << shift, by_low << shift, &left);
    *rest = left >> shift;
    return (wide)(high / by_low) << 64 | result;
  }
  // The quotient has one digit. That of the upper halves is right or 1 too large.
  int shift = __builtin_clzll(by_high);
  uint64_t unused, top = (uint64_t)((by << shift) >> 64);
  uint64_t result = digit((uint64_t)(of >> 65), (uint64_t)(of >> 1), top, &unused) >> (63 - shift);
  if (result != 0) result -= 1;
  wide left = of - result * by;
  if (left >= by) result += 1, left -= by;
  return *rest = left, result;
}

static wide size(__int128 it) { return it < 0 ? -(wide)it : (wide)it; }

LLVM_CALLS wide __udivti3(wide of, wide by) { return divide(of, by, &(wide){0}); }
LLVM_CALLS wide __umodti3(wide of, wide by) {
  wide rest;
  divide(of, by, &rest);
  return rest;
}
LLVM_CALLS __int128 __divti3(__int128 of, __int128 by) {
  wide result = divide(size(of), size(by), &(wide){0});
  return (__int128)((of < 0) == (by < 0) ? result : -result);
}
LLVM_CALLS __int128 __modti3(__int128 of, __int128 by) {
  wide rest;
  divide(size(of), size(by), &rest);
  return (__int128)(of < 0 ? -rest : rest);
}

// ---- Floats

// The highest 64 bits, of which the last also says whether any after it was set, and by how many bits the number is longer. So the
// processor rounds these as it would round all, since no float has as many.
static uint64_t start(wide it, int *more) {
  uint64_t high = (uint64_t)(it >> 64);
  *more = high == 0 ? 0 : 64 - __builtin_clzll(high);
  uint64_t top = (uint64_t)(it >> *more);
  return top | ((wide)top << *more != it);
}

// Two to the power of up to 64.
static float power(int of) { return of == 0 ? 1 : 2 * (float)((uint64_t)1 << (of - 1)); }

LLVM_CALLS double __floatuntidf(wide it) {
  int more;
  double top = (double)start(it, &more);
  return top * power(more);
}
LLVM_CALLS float __floatuntisf(wide it) {
  int more;
  float top = (float)start(it, &more);
  return top * power(more);
}
LLVM_CALLS double __floattidf(__int128 it) { return it < 0 ? -__floatuntidf(size(it)) : __floatuntidf(size(it)); }
LLVM_CALLS float __floattisf(__int128 it) { return it < 0 ? -__floatuntisf(size(it)) : __floatuntisf(size(it)); }
