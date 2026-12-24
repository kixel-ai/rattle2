// What `c_abi_raw` declares, but for what the runtime of `mir2llvm` has. `imports.axioms` has the contract of each.

#include <stdbool.h>
#include <stdint.h>

typedef struct {
  uint64_t time;
  float level;
  uint16_t channel;
} Sample;

typedef struct {
  double x, y;
} Point;

typedef struct {
  uint64_t start, end;
  uint8_t side;
} Span;

bool c_abi_is_odd(int8_t small);
uint32_t c_abi_first(const uint32_t *values, uintptr_t len);
Sample c_abi_later(Sample sample, uint64_t by);
Point c_abi_swapped(Point point);
Span c_abi_shifted(uint64_t by, Span span);

bool c_abi_is_odd(int8_t small) { return small & 1; }

uint32_t c_abi_first(const uint32_t *values, uintptr_t len) {
  // The length is there to be passed. A caller has at least one.
  return len == 0 ? 0 : values[0];
}

Sample c_abi_later(Sample sample, uint64_t by) {
  sample.time += by;
  return sample;
}

Point c_abi_swapped(Point point) { return (Point){.x = point.y, .y = point.x}; }

Span c_abi_shifted(uint64_t by, Span span) {
  span.start += by;
  span.end += by;
  return span;
}
