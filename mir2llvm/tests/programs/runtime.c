// Asks of the runtime what MIR asks of it, on the system that this runs on.

#include "system.h"

#include <stdatomic.h>

void *mir2llvm_allocate(uint64_t size, uint64_t align);
void *mir2llvm_allocate_zeroed(uint64_t size, uint64_t align);
void *mir2llvm_reallocate(void *block, uint64_t size, uint64_t new_size, uint64_t align);
void mir2llvm_deallocate(void *block, uint64_t size, uint64_t align);
void mir2llvm_wait(void *word, uint32_t expected, uint64_t nanoseconds, bool has_timeout);
void mir2llvm_wake(void *word, uint32_t count);
int64_t mir2llvm_write(uint32_t file, const void *bytes, uint64_t size);
int mir2llvm_compare_bytes(const void *first, const void *second, size_t size);

// Of counted.c.
extern long blocks;

static int failures;
#define CHECK(condition) \
  if (!(condition)) failures += 1, puts("runtime: " #condition)

// ---- Memory

static bool holds(const uint8_t *block, uint64_t size, uint8_t start) {
  for (uint64_t at = 0; at < size; at += 1) {
    if (block[at] != (uint8_t)(start + 31 * at)) return false;
  }
  return true;
}

static void fill(uint8_t *block, uint64_t size, uint8_t start) {
  for (uint64_t at = 0; at < size; at += 1) block[at] = (uint8_t)(start + 31 * at);
}

static void memory(void) {
  static const uint64_t sizes[] = {1, 15, 16, 17, 24, 100, 4096, 100000}, aligns[] = {1, 8, 16, 32, 64, 4096, 16384};
  enum { SIZES = sizeof sizes / sizeof *sizes, ALIGNS = sizeof aligns / sizeof *aligns };
  for (int a = 0; a < ALIGNS; a += 1) {
    uint64_t align = aligns[a];
    for (int from = 0; from < SIZES; from += 1) {
      uint64_t size = sizes[from];
      uint8_t *block = mir2llvm_allocate(size, align);
      CHECK(block != NULL && (uintptr_t)block % align == 0);
      CHECK(blocks == 1);
      // What is freed here may come back below, and has to be zero then.
      fill(block, size, 1);
      mir2llvm_deallocate(block, size, align);
      CHECK(blocks == 0);
      for (int to = 0; to < SIZES; to += 1) {
        uint64_t new_size = sizes[to], least = size < new_size ? size : new_size;
        block = mir2llvm_allocate_zeroed(size, align);
        CHECK(block != NULL && (uintptr_t)block % align == 0);
        bool is_zero = true;
        for (uint64_t at = 0; at < size; at += 1) is_zero &= block[at] == 0;
        CHECK(is_zero);
        fill(block, size, 7);
        block = mir2llvm_reallocate(block, size, new_size, align);
        CHECK(block != NULL && (uintptr_t)block % align == 0);
        CHECK(holds(block, least, 7));
        fill(block, new_size, 9);
        CHECK(blocks == 1);
        // To nothing and back.
        block = mir2llvm_reallocate(block, new_size, 0, align);
        CHECK(blocks == 0 && (uintptr_t)block % align == 0);
        block = mir2llvm_reallocate(block, 0, size, align);
        CHECK(blocks == 1);
        fill(block, size, 3);
        mir2llvm_deallocate(block, size, align);
        CHECK(blocks == 0);
      }
    }
    CHECK(mir2llvm_allocate((uint64_t)INT64_MAX + 1, align) == NULL);
  }
  uint8_t *block = mir2llvm_allocate(16, 8);
  fill(block, 16, 5);
  CHECK(mir2llvm_reallocate(block, 16, (uint64_t)INT64_MAX + 1, 8) == NULL);
  CHECK(holds(block, 16, 5));
  mir2llvm_deallocate(block, 16, 8);
  CHECK(blocks == 0);
  block = mir2llvm_allocate(16, 16);
  CHECK(block != NULL);
  fill(block, 16, 5);
  CHECK(mir2llvm_reallocate(block, 16, (uint64_t)INT64_MAX - 15, 16) == NULL);
  CHECK(holds(block, 16, 5));
  mir2llvm_deallocate(block, 16, 16);
  CHECK(blocks == 0);
}

static void comparison(void) {
  CHECK(mir2llvm_compare_bytes(NULL, NULL, 0) == 0);
  static const uint8_t first[] = {1, 2}, second[] = {1, 3};
  CHECK(mir2llvm_compare_bytes(first, second, sizeof first) < 0);
}

// ---- Numbers of 128 bits

typedef unsigned __int128 wide;
extern wide __udivti3(wide of, wide by);
extern wide __umodti3(wide of, wide by);
extern __int128 __divti3(__int128 of, __int128 by);
extern __int128 __modti3(__int128 of, __int128 by);
extern double __floatuntidf(wide value);
extern float __floatuntisf(wide value);
extern double __floattidf(__int128 value);
extern float __floattisf(__int128 value);

static wide size(__int128 value) { return value < 0 ? -(wide)value : (wide)value; }

static uint64_t next(void) {
  static uint64_t state;
  uint64_t it = state += 0x9e3779b97f4a7c15u;
  it = (it ^ it >> 30) * 0xbf58476d1ce4e5b9u;
  it = (it ^ it >> 27) * 0x94d049bb133111ebu;
  return it ^ it >> 31;
}

// A number of any length, and often one beside a power of two.
static wide some(void) {
  wide it = (wide)next() << 64 | next();
  if (next() % 3 == 0) it = (~(wide)0 << next() % 128) - next() % 3;
  return it >> next() % 128;
}

// The quotient and the rest are right if they make the number again, the rest is smaller than the divisor, and nothing wraps.
static void division(void) {
  for (int at = 0; at < 20000000; at += 1) {
    wide of = some(), by = some(), product;
    while (by == 0) by = some();
    wide result = __udivti3(of, by), rest = __umodti3(of, by);
    CHECK(rest < by && !__builtin_mul_overflow(result, by, &product) && product + rest == of && product <= of);
    __int128 left = (__int128)of, right = (__int128)by;
    // It rounds toward zero, so the rest has the sign of the number.
    __int128 signed_result = __divti3(left, right), signed_rest = __modti3(left, right);
    CHECK((wide)signed_result * by + (wide)signed_rest == of && size(signed_rest) < size(right));
    CHECK(signed_rest == 0 || (signed_rest < 0) == (left < 0));
    CHECK(size(signed_result) == __udivti3(size(left), size(right)));
  }
}

// How far this float, which is a whole number, is from the number. Its first bits are `digits`, and `more` zeros follow.
static wide distance(uint64_t digits, int more, wide it) {
  wide own = more >= 0 ? (wide)digits << more : digits >> -more;
  return own > it ? own - it : it - own;
}

// No float with so many bits is closer than this one, and of two that are as close it is the even one.
static bool is_nearest(uint64_t digits, int more, wide it) {
  // The numbers here are longer than a float's digits, and those before and after it are too.
  wide own = distance(digits, more, it), before = distance(digits - 1, more, it), after = distance(digits + 1, more, it);
  bool is_even = digits % 2 == 0;
  return own <= before && own <= after && (is_even || (own != before && own != after));
}

extern double roundeven(double);
extern float roundevenf(float);

// Python round, preserving the sign of zero. Function pointers keep clang from
// replacing the calls with the target's rounding instructions.
static void rounding(void) {
  double (*volatile large)(double) = roundeven;
  float (*volatile small)(float) = roundevenf;
  static const struct { double input, expected; } cases[] = {
    {0, 0}, {0.5, 0}, {1.5, 2}, {2.5, 2}, {3.5, 4},
    {0x1.fffffep-2, 0}, {0x1.000002p-1, 1}, {0x1.fffffep22, 0x1p23},
  };
  for (unsigned i = 0; i < sizeof cases / sizeof *cases; ++i) {
    for (int sign = -1; sign <= 1; sign += 2) {
      double input = sign * cases[i].input, expected = sign * cases[i].expected;
      double got = large(input);
      float got32 = small((float)input), expected32 = (float)expected;
      uint64_t a, b;
      uint32_t c, d;
      __builtin_memcpy(&a, &expected, sizeof a);
      __builtin_memcpy(&b, &got, sizeof b);
      __builtin_memcpy(&c, &expected32, sizeof c);
      __builtin_memcpy(&d, &got32, sizeof d);
      CHECK(a == b && c == d);
    }
  }
  CHECK(large(0x1.fffffffffffffp-2) == 0 && large(0x1.0000000000001p-1) == 1);
  CHECK(large(0x1.fffffffffffffp51) == 0x1p52);
}

static void floats(void) {
  rounding();
  for (int at = 0; at < 200000; at += 1) {
    // With the lowest bit of a float's digits at least 2 above that of the number, and the highest too low to be infinite.
    wide it = some() >> 1 | (wide)1 << 60;
    uint64_t bits;
    uint32_t few;
    double large = __floatuntidf(it), negative = __floattidf(-(__int128)it);
    float small = __floatuntisf(it);
    __builtin_memcpy(&bits, &large, sizeof bits);
    __builtin_memcpy(&few, &small, sizeof few);
    CHECK(negative == -large && __floattisf(-(__int128)it) == -small);
    CHECK(is_nearest(bits % ((uint64_t)1 << 52) | (uint64_t)1 << 52, (int)(bits >> 52) - 1075, it));
    CHECK(is_nearest(few % (1u << 23) | 1u << 23, (int)(few >> 23) - 150, it));
  }
  CHECK(__floatuntidf(0) == 0 && __floatuntisf(7) == 7 && __floattidf(-7) == -7);
  // It rounds up to what no `float` has.
  CHECK(__floatuntisf(~(wide)0) == __builtin_inff());
}

// ---- The stack

// A function that has many pages, of which it touches only the last. On Windows it has to ask for each.
__attribute__((noinline)) static uint8_t deep(uint32_t it) {
  volatile uint8_t pages[600000];
  pages[it] = (uint8_t)it;
  return pages[it];
}

// ---- Waiting

enum { TURNS = 20000, SLEEPERS = 8, ROUNDS = 300 };

static _Atomic uint32_t turn, round_number, arrived, permits;

static void wait_while(_Atomic uint32_t *word, uint32_t it) {
  while (atomic_load(word) == it) mir2llvm_wait(word, it, 0, false);
}

// Two threads take turns, so each of them sleeps and wakes the other all the time.
THREAD(answers, of) {
  (void)of;
  for (uint32_t at = 0; at < TURNS; at += 1) {
    wait_while(&turn, 2 * at);
    atomic_store(&turn, 2 * at + 2);
    mir2llvm_wake(&turn, 1);
  }
  return 0;
}

static void turns(void) {
  thread other;
  CHECK(starts(&other, answers, NULL));
  for (uint32_t at = 0; at < TURNS; at += 1) {
    atomic_store(&turn, 2 * at + 1);
    mir2llvm_wake(&turn, 1);
    wait_while(&turn, 2 * at + 1);
  }
  ends(other);
}

// All sleep on one word, and one wake is for all of them.
THREAD(sleeps, of) {
  (void)of;
  for (uint32_t at = 0; at < ROUNDS; at += 1) {
    atomic_fetch_add(&arrived, 1);
    wait_while(&round_number, at);
  }
  // Then each takes one permit.
  while (true) {
    uint32_t left = atomic_load(&permits);
    if (left == 0) {
      mir2llvm_wait(&permits, 0, 0, false);
    } else if (atomic_compare_exchange_strong(&permits, &left, left - 1)) {
      return 0;
    }
  }
}

static void crowd(void) {
  thread all[SLEEPERS];
  for (int it = 0; it < SLEEPERS; it += 1) CHECK(starts(&all[it], sleeps, NULL));
  for (uint32_t at = 0; at < ROUNDS; at += 1) {
    // As in Rattle, a timeout of zero lets others run.
    while (atomic_load(&arrived) != SLEEPERS * (at + 1)) mir2llvm_wait(&arrived, 0, 0, true);
    atomic_store(&round_number, at + 1);
    mir2llvm_wake(&round_number, UINT32_MAX);
  }
  for (int it = 0; it < SLEEPERS; it += 1) {
    atomic_fetch_add(&permits, 1);
    mir2llvm_wake(&permits, 1);
  }
  for (int it = 0; it < SLEEPERS; it += 1) ends(all[it]);
}

static void alone(void) {
  uint32_t word = 1;
  // It has another value by now, so nobody will wake us for it.
  mir2llvm_wait(&word, 0, 0, false);
  mir2llvm_wait(&word, 0, UINT64_MAX, true);
  // Nobody does here either, but the time ends.
  mir2llvm_wait(&word, 1, 1, true);
  mir2llvm_wait(&word, 1, 2000000, true);
  mir2llvm_wake(&word, 0);
  mir2llvm_wake(&word, 1);
  mir2llvm_wake(&word, UINT32_MAX);
}

// A wake that gets lost makes the program wait forever.
THREAD(watches, of) {
  (void)of;
  pauses(60);
  puts("runtime: it waits forever");
  exit(4);
}

int main(void) {
  division();
  thread watch;
  CHECK(starts(&watch, watches, NULL));
  memory();
  comparison();
  floats();
  CHECK(deep(3) == 3);
  alone();
  turns();
  crowd();
  static const char text[] = "runtime: written\n";
  CHECK(mir2llvm_write(1, text, sizeof text - 1) == sizeof text - 1);
  CHECK(mir2llvm_write(2, text, 0) == 0);
  CHECK(mir2llvm_write(3, text, 1) == -9);
  return failures == 0 ? 0 : 3;
}
