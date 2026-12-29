// Calls the functions of wide.mir, for whose operators some processor has no instruction, and that of local.mir. The answers for the
// former are Python's.

#include "system.h"

typedef unsigned __int128 wide;
#define WIDE(high, low) ((wide)(high##ull) << 64 | (low##ull))

uint32_t wide_unsigned(const wide *of, wide *by, wide *quotient);
uint32_t wide_signed(const wide *of, wide *by, wide *quotient);
uint32_t wide_rounds(double *f64, float *f32);
uint32_t wide_floats(const wide *of, uint64_t *f64, uint64_t *signed_f64, uint32_t *f32, uint32_t *signed_f32);

// A division leaves its remainder in place of the divisor.
static const struct {
  wide of, by, quotient, rest, signed_quotient, signed_rest;
  // Of the number without a sign, and with one.
  uint64_t doubles[2];
  uint32_t floats[2];
} rows[] = {
    {WIDE(0x0, 0x7), WIDE(0x0, 0x3), WIDE(0x0, 0x2), WIDE(0x0, 0x1), WIDE(0x0, 0x2), WIDE(0x0, 0x1), {0x401c000000000000, 0x401c000000000000}, {0x40e00000, 0x40e00000}},
    {WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0x0, 0x1), WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0x0, 0x0), WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0x0, 0x0), {0x47f0000000000000, 0xbff0000000000000}, {0x7f800000, 0xbf800000}},
    {WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0x0, 0x1), WIDE(0x0, 0x0), WIDE(0x0, 0x1), WIDE(0x0, 0x0), {0x47f0000000000000, 0xbff0000000000000}, {0x7f800000, 0xbf800000}},
    {WIDE(0x8000000000000000, 0x0), WIDE(0x0, 0x3), WIDE(0x2aaaaaaaaaaaaaaa, 0xaaaaaaaaaaaaaaaa), WIDE(0x0, 0x2), WIDE(0xd555555555555555, 0x5555555555555556), WIDE(0xffffffffffffffff, 0xfffffffffffffffe), {0x47e0000000000000, 0xc7e0000000000000}, {0x7f000000, 0xff000000}},
    {WIDE(0xffffffffffffffff, 0xffffffffffffffff), WIDE(0x1, 0x0), WIDE(0x0, 0xffffffffffffffff), WIDE(0x0, 0xffffffffffffffff), WIDE(0x0, 0x0), WIDE(0xffffffffffffffff, 0xffffffffffffffff), {0x47f0000000000000, 0xbff0000000000000}, {0x7f800000, 0xbf800000}},
    {WIDE(0x5, 0x9), WIDE(0x1, 0x1), WIDE(0x0, 0x5), WIDE(0x0, 0x4), WIDE(0x0, 0x5), WIDE(0x0, 0x4), {0x4414000000000000, 0x4414000000000000}, {0x60a00000, 0x60a00000}},
    {WIDE(0xffffffffffffffff, 0xfffffffffffffffa), WIDE(0x8000000000000000, 0x1), WIDE(0x0, 0x1), WIDE(0x7fffffffffffffff, 0xfffffffffffffff9), WIDE(0x0, 0x0), WIDE(0xffffffffffffffff, 0xfffffffffffffffa), {0x47f0000000000000, 0xc018000000000000}, {0x7f800000, 0xc0c00000}},
    {WIDE(0x8000000000000000, 0x0), WIDE(0x0, 0x8000000000000001), WIDE(0x0, 0xfffffffffffffffe), WIDE(0x0, 0x2), WIDE(0xffffffffffffffff, 0x2), WIDE(0xffffffffffffffff, 0xfffffffffffffffe), {0x47e0000000000000, 0xc7e0000000000000}, {0x7f000000, 0xff000000}},
    {WIDE(0x1000000000, 0x800000000000), WIDE(0x0, 0x8ac7230489e80000), WIDE(0x0, 0x1d83c94fb6), WIDE(0x0, 0x7235350f5d100000), WIDE(0x0, 0x1d83c94fb6), WIDE(0x0, 0x7235350f5d100000), {0x4630000000000000, 0x4630000000000000}, {0x71800000, 0x71800000}},
    {WIDE(0x800000000000040, 0x0), WIDE(0x20, 0x0), WIDE(0x0, 0x40000000000002), WIDE(0x0, 0x0), WIDE(0x0, 0x40000000000002), WIDE(0x0, 0x0), {0x47a0000000000000, 0x47a0000000000000}, {0x7d000000, 0x7d000000}},
    {WIDE(0x4000004000000, 0x0), WIDE(0x29d, 0x42b64e76714244cb), WIDE(0x0, 0x187b1266a6b), WIDE(0x6f, 0x1b357625a7af3127), WIDE(0x0, 0x187b1266a6b), WIDE(0x6f, 0x1b357625a7af3127), {0x4710000010000000, 0x4710000010000000}, {0x78800000, 0x78800000}},
    {WIDE(0xfffffffeffffffff, 0xffffffffffffffff), WIDE(0x0, 0xffffffff00000001), WIDE(0x0, 0xfffffffffffffffe), WIDE(0x0, 0xfffffffe00000001), WIDE(0xffffffffffffffff, 0xfffffffeffffffff), WIDE(0x0, 0x0), {0x47efffffffe00000, 0xc5f0000000000000}, {0x7f800000, 0xef800000}},
    {WIDE(0x8000000000000000, 0xffffffffffffffff), WIDE(0x0, 0xffffffffffffffff), WIDE(0x0, 0x8000000000000001), WIDE(0x0, 0x8000000000000000), WIDE(0xffffffffffffffff, 0x8000000000000001), WIDE(0xffffffffffffffff, 0x8000000000000000), {0x47e0000000000000, 0xc7e0000000000000}, {0x7f000000, 0xff000000}},
    {WIDE(0x33, 0xd8f16adf91b7584a), WIDE(0x0, 0x105), WIDE(0x0, 0x32daac0e96a09472), WIDE(0x0, 0x10), WIDE(0x0, 0x32daac0e96a09472), WIDE(0x0, 0x10), {0x4449ec78b56fc8dc, 0x4449ec78b56fc8dc}, {0x624f63c6, 0x624f63c6}},
    {WIDE(0x1c, 0xc2ce6f447ed4d57b), WIDE(0x1, 0x612e7696a6cecc1b), WIDE(0x0, 0x14), WIDE(0x1, 0x2b2d2b7f76ace35f), WIDE(0x0, 0x14), WIDE(0x1, 0x2b2d2b7f76ace35f), {0x443cc2ce6f447ed5, 0x443cc2ce6f447ed5}, {0x61e61673, 0x61e61673}},
    {WIDE(0x1, 0x7ce42c8218072e8c), WIDE(0x1, 0x9b810e766ec9d287), WIDE(0x0, 0x0), WIDE(0x1, 0x7ce42c8218072e8c), WIDE(0x0, 0x0), WIDE(0x1, 0x7ce42c8218072e8c), {0x43f7ce42c8218073, 0x43f7ce42c8218073}, {0x5fbe7216, 0x5fbe7216}},
    {WIDE(0x11, 0x7204e52db2221a58), WIDE(0x78fea1519755d4c1, 0x3a902931cd447e35), WIDE(0x0, 0x0), WIDE(0x11, 0x7204e52db2221a58), WIDE(0x0, 0x0), WIDE(0x11, 0x7204e52db2221a58), {0x44317204e52db222, 0x44317204e52db222}, {0x618b9027, 0x618b9027}},
    {WIDE(0x1, 0x51431193e6c3f339), WIDE(0x0, 0x1b), WIDE(0x0, 0xc7dbe47d923b3ac), WIDE(0x0, 0x15), WIDE(0x0, 0xc7dbe47d923b3ac), WIDE(0x0, 0x15), {0x43f51431193e6c3f, 0x43f51431193e6c3f}, {0x5fa8a189, 0x5fa8a189}},
    {WIDE(0xe1988ad9f06c144a, 0x25b413f8a9a021e), WIDE(0x1, 0x37730edfafbd67f9), WIDE(0x0, 0xb96e77baed614f0f), WIDE(0x1, 0x2fa220f8e1121387), WIDE(0xffffffffffffffff, 0xe70248aa6620868c), WIDE(0xffffffffffffffff, 0x1b3867a1578cff2), {0x47ec33115b3e0d83, 0xc7be6775260f93ec}, {0x7f61988b, 0xfdf33ba9}},
    {WIDE(0x38712b8bc, 0x76f3787b9d179e0), WIDE(0x1, 0x7eed8d14f06d3fef), WIDE(0x0, 0x25bbbf9f6), WIDE(0x0, 0xa0535228c5119336), WIDE(0x0, 0x25bbbf9f6), WIDE(0x0, 0xa0535228c5119336), {0x460c3895c5e03b7a, 0x460c3895c5e03b7a}, {0x7061c4ae, 0x7061c4ae}},
    {WIDE(0x2b, 0x3b1a11df587fd280), WIDE(0x0, 0x75c2cd789b), WIDE(0x0, 0x5dfab931), WIDE(0x0, 0x167ca5b9d5), WIDE(0x0, 0x5dfab931), WIDE(0x0, 0x167ca5b9d5), {0x44459d8d08efac40, 0x44459d8d08efac40}, {0x622cec68, 0x622cec68}},
    {WIDE(0xd6a8ac4ba, 0x5805975ed2f89d9), WIDE(0x666678, 0xa46d6753ec148cb5), WIDE(0x0, 0x218a), WIDE(0x21fa7f, 0x4834d4ca03f85b47), WIDE(0x0, 0x218a), WIDE(0x21fa7f, 0x4834d4ca03f85b47), {0x462ad51589740b01, 0x462ad51589740b01}, {0x7156a8ac, 0x7156a8ac}},
    {WIDE(0x2e, 0xfe175330a11d459a), WIDE(0x0, 0xbe3edc0a1ef2a4f1), WIDE(0x0, 0x3f), WIDE(0x0, 0x2c9f2cb30366ae4b), WIDE(0x0, 0x3f), WIDE(0x0, 0x2c9f2cb30366ae4b), {0x44477f0ba998508f, 0x44477f0ba998508f}, {0x623bf85d, 0x623bf85d}},
    {WIDE(0xbf9270f4e, 0xb8b333a8e5446dd4), WIDE(0x1b03cd1, 0xf79b17aeefba91fd), WIDE(0x0, 0x717), WIDE(0xa7daac, 0x3c1e4a6341836519), WIDE(0x0, 0x717), WIDE(0xa7daac, 0x3c1e4a6341836519), {0x4627f24e1e9d7166, 0x4627f24e1e9d7166}, {0x713f9271, 0x713f9271}},
    {WIDE(0x3099fdf5ab99254a, 0xe901e35cd47d380d), WIDE(0x0, 0x966baea148beab13), WIDE(0x0, 0x52b6f42aed743953), WIDE(0x0, 0x58f0b3fbaef885e4), WIDE(0x0, 0x52b6f42aed743953), WIDE(0x0, 0x58f0b3fbaef885e4), {0x47c84cfefad5cc93, 0x47c84cfefad5cc93}, {0x7e4267f8, 0x7e4267f8}},
};

// A half goes to the even one, and an infinity and a zero stay as they are. All but the last few are exact as an `f32` too.
static const double whole[][2] = {
    {0.0, 0.0}, {-0.0, -0.0}, {0.25, 0.0}, {0.5, 0.0}, {-0.5, -0.0}, {0.75, 1.0}, {-0.75, -1.0}, {1.0, 1.0},
    {1.25, 1.0}, {1.5, 2.0}, {1.75, 2.0}, {2.5, 2.0}, {-2.5, -2.0}, {2.75, 3.0}, {3.5, 4.0}, {-3.5, -4.0},
    {7.5, 8.0}, {0x1p-126, 0.0}, {-0x1p-149, -0.0}, {0x1.000002p-1, 1.0}, {0x1.fffffep-2, 0.0}, {4194303.5, 4194304.0},
    {4194304.5, 4194304.0}, {4194305.5, 4194306.0}, {8388607.5, 8388608.0}, {8388609.0, 8388609.0}, {0x1.fffffep127, 0x1.fffffep127},
    {__builtin_inf(), __builtin_inf()}, {-__builtin_inf(), -__builtin_inf()},
    // Only as an `f64`.
    {0x1.0000000000001p-1, 1.0}, {0x1.fffffffffffffp-2, 0.0}, {2251799813685248.5, 2251799813685248.0},
    {4503599627370494.5, 4503599627370494.0}, {4503599627370495.5, 4503599627370496.0}, {4503599627370497.0, 4503599627370497.0},
};
enum { WHOLE = sizeof whole / sizeof *whole, DOUBLES = 6 };

static bool is_same(double a, double b) { return a == b && __builtin_signbit(a) == __builtin_signbit(b); }

// However this thread rounds.
static bool rounds(int way) {
  if (fesetround(way) != 0 || fegetround() != way) return false;
  bool is_right = true;
  for (int it = 0; it < WHOLE; it++) {
    double f64 = whole[it][0];
    float f32 = it < WHOLE - DOUBLES ? (float)f64 : 0;
    wide_rounds(&f64, &f32);
    is_right &= is_same(f64, whole[it][1]) && (it >= WHOLE - DOUBLES || is_same(f32, whole[it][1]));
  }
  return fesetround(0) == 0 && is_right;
}

// Adds to a number that each thread has for itself, and gives the sum.
uint32_t local_next(uint32_t more);
uint64_t local_other(uint64_t replacement);

THREAD(counts, own) {
  if (local_other(9) == 0 && local_next(5) == 5 && local_other(0) == 9) *(uint32_t *)own = local_next(2);
  return 0;
}

static bool is_local(void) {
  uint32_t other = 0;
  thread it;
  if (local_next(1) != 1 || local_other(UINT64_MAX) != 0 || !starts(&it, counts, &other)) return false;
  ends(it);
  return other == 7 && local_next(1) == 2 && local_other(0) == UINT64_MAX;
}

int main(void) {
  if (!is_local()) return puts("two threads have one number"), 3;
  if (!rounds(0) || !rounds(TOWARD_ZERO)) return puts("another whole number"), 3;
  for (size_t it = 0; it < sizeof rows / sizeof *rows; it++) {
    wide rest = rows[it].by, quotient = 0;
    wide_unsigned(&rows[it].of, &rest, &quotient);
    if (quotient != rows[it].quotient || rest != rows[it].rest) return puts("another unsigned quotient"), 3;
    rest = rows[it].by;
    wide_signed(&rows[it].of, &rest, &quotient);
    if (quotient != rows[it].signed_quotient || rest != rows[it].signed_rest) return puts("another signed quotient"), 3;
    uint64_t doubles[2];
    uint32_t floats[2];
    wide_floats(&rows[it].of, &doubles[0], &doubles[1], &floats[0], &floats[1]);
    for (int own = 0; own < 2; own++) {
      if (doubles[own] != rows[it].doubles[own] || floats[own] != rows[it].floats[own]) return puts("another float"), 3;
    }
  }
  return 0;
}
