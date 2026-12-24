// Counts the blocks that runtime.c has of the system, as it calls these in place of the system's own.

#include <stddef.h>

void *malloc(size_t size);
void *calloc(size_t count, size_t size);
void free(void *block);

long blocks;

static void *count(void *block) { return blocks += block != NULL, block; }

void *counted_malloc(size_t size) { return count(malloc(size)); }
void *counted_calloc(size_t number, size_t size) { return count(calloc(number, size)); }
void counted_free(void *block) { blocks -= 1, free(block); }

#ifdef _WIN32
void *_aligned_malloc(size_t size, size_t align);
void _aligned_free(void *block);
void *counted_aligned_malloc(size_t size, size_t align) { return count(_aligned_malloc(size, align)); }
void counted_aligned_free(void *block) { blocks -= 1, _aligned_free(block); }
#else
int posix_memalign(void **block, size_t align, size_t size);
int counted_posix_memalign(void **block, size_t align, size_t size) {
  int error = posix_memalign(block, align, size);
  blocks += error == 0;
  return error;
}
#endif
