// What the test programs take from each system. They include only headers that come with the compiler, as the runtime does, so that
// any host makes them for each target.

#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

int puts(const char *text);
_Noreturn void exit(int code);

// How this thread rounds. To the nearest is 0 on each system.
int fesetround(int way);
int fegetround(void);
#ifdef _WIN32
#define TOWARD_ZERO 0x300
#elif defined(__ANDROID__) && defined(__aarch64__)
#define TOWARD_ZERO 3
#elifdef __aarch64__
#define TOWARD_ZERO 0xc00000
#else
#define TOWARD_ZERO 0xc00
#endif

#ifdef _WIN32

void *CreateThread(void *attributes, size_t stack, uint32_t (*run)(void *), void *of, uint32_t flags, uint32_t *id);
uint32_t WaitForSingleObject(void *handle, uint32_t milliseconds);
int CloseHandle(void *handle);
void Sleep(uint32_t milliseconds);
#define THREAD(name, of) static uint32_t name(void *of)
typedef void *thread;
static inline bool starts(thread *it, uint32_t (*run)(void *), void *of) { return (*it = CreateThread(NULL, 0, run, of, 0, NULL)) != NULL; }
static inline void ends(thread it) { WaitForSingleObject(it, UINT32_MAX), CloseHandle(it); }
static inline void pauses(uint32_t seconds) { Sleep(1000 * seconds); }

#else

#ifdef __APPLE__
typedef void *thread;
#else
typedef unsigned long thread;
#endif
int pthread_create(thread *it, const void *attributes, void *(*run)(void *), void *of);
int pthread_join(thread it, void **result);
unsigned sleep(unsigned seconds);
#define THREAD(name, of) static void *name(void *of)
static inline bool starts(thread *it, void *(*run)(void *), void *of) { return pthread_create(it, NULL, run, of) == 0; }
static inline void ends(thread it) { pthread_join(it, NULL); }
static inline void pauses(uint32_t seconds) { sleep(seconds); }

#endif
