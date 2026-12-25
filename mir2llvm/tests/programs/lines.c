// Asks the system who called, from a function that C gives to one of ours. It prints where each return address is, from an export on,
// and lines.rs compares what a symbolizer says of these with the source.

#include "system.h"

#ifdef _WIN32
#define OURS __declspec(dllimport)
uint16_t RtlCaptureStackBackTrace(uint32_t skipped, uint32_t count, void **frames, uint32_t *hash);
static int walks(void **frames, int count) { return RtlCaptureStackBackTrace(0, (uint32_t)count, frames, NULL); }
#else
#define OURS
int backtrace(void **frames, int count);
#ifdef __aarch64__
#define CALL 4
#else
#define CALL 1
#endif
static int walks(void **frames, int count) {
  count = backtrace(frames, count);
#ifdef __ANDROID__
  // It gives an address in each call, and everyone else the one after it.
  for (int it = 0; it < count; it++) frames[it] = (char *)frames[it] + CALL;
#endif
  return count;
}
#endif

typedef struct {
  uint64_t time;
  float level;
  uint16_t channel;
} Sample;

typedef struct {
  void (*function)(void *);
  void *context;
} Visit;

OURS uint32_t c_abi_nth(const uint32_t *values, uintptr_t len, uintptr_t index, Visit visit);
OURS Sample c_abi_crowded(uint64_t a, uint64_t b, uint64_t c, uint64_t d, Visit visit, Sample sample, uint8_t side, uint8_t last);

static void *frames[64];
static int count;
static void visits(void *context) { *(int *)context = walks(frames, 64); }

// Where `main` goes on. If the system finds that, it came through the library.
static void *after;

__attribute__((noinline, disable_tail_calls)) static void calls(bool is_nth) {
  after = __builtin_return_address(0);
  Visit visit = {visits, &count};
  if (is_nth) {
    uint32_t values[] = {1, 2, 3};
    c_abi_nth(values, 3, 1, visit);
  } else {
    c_abi_crowded(1, 2, 3, 4, visit, (Sample){.time = 5}, 0, 6);
  }
}

// The address as a number from the export's on, which wraps around.
static void prints(const void *address) {
  uint64_t from = (uint64_t)(uintptr_t)address - (uint64_t)(uintptr_t)&c_abi_nth;
  char text[] = "frame 0000000000000000";
  for (size_t at = sizeof text - 2; from != 0; at--, from >>= 4) text[at] = "0123456789abcdef"[from & 15];
  puts(text);
}

int main(void) {
  static const char *const names[] = {"crowded", "nth"};
  for (int own = 0; own < 2; own++) {
    calls(own);
    puts(names[own]);
    bool is_through = false;
    for (int it = 0; it < count && !is_through; it++) {
      prints(frames[it]);
      is_through = frames[it] == after;
    }
    if (!is_through) return puts("the system loses its way in the library"), 3;
  }
  return 0;
}
