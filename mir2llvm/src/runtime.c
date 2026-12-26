// What a translation needs from the system. It includes only headers that come with the compiler, and names what it takes from
// the C library, so that `clang` compiles it for each target.
//
// Only tests check it. Rattle's proof ends at the MIR, which says what each of these has to do.

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// ---- Memory

void *malloc(size_t size);
void *calloc(size_t count, size_t size);
void *realloc(void *block, size_t size);
void free(void *block);
void *memcpy(void *restrict to, const void *restrict from, size_t size);
int memcmp(const void *first, const void *second, size_t size);
void *memset(void *block, int byte, size_t size);
_Noreturn void abort(void);

#ifdef _WIN32
void *_aligned_malloc(size_t size, size_t align);
void _aligned_free(void *block);
#else
int posix_memalign(void **block, size_t align, size_t size);
#endif

// What `malloc` aligns to on each target here.
#define MALLOC_ALIGN 16

// Whether `malloc` aligns such a block. Some allocators align one only as far as its size is a multiple of, so 24 bytes only to 8.
static bool is_plain(size_t size, size_t align) {
  return align <= MALLOC_ALIGN && size != 0 && (size & (align - 1)) == 0;
}

// Apart from the rest, which so needs no stack.
__attribute__((noinline, cold)) static void *allocate_aligned(size_t size, size_t align, bool is_zeroed) {
#ifdef _WIN32
  void *block = _aligned_malloc(size, align);
#else
  void *block = NULL;
  if (posix_memalign(&block, align < sizeof(void *) ? sizeof(void *) : align, size) != 0) return NULL;
#endif
  if (block != NULL && is_zeroed) memset(block, 0, size);
  return block;
}

// Null is a failure. A block is one that Rust's own allocator could have made, but for Windows.
static void *allocate(size_t size, size_t align, bool is_zeroed) {
  if (size > (size_t)INT64_MAX - (align - 1)) return NULL;
  if (is_plain(size, align)) return is_zeroed ? calloc(1, size) : malloc(size);
  return allocate_aligned(size, align, is_zeroed);
}

// For these the size isn't 0.
void *mir2llvm_allocate(uint64_t size, uint64_t align) { return allocate(size, align, false); }
void *mir2llvm_allocate_zeroed(uint64_t size, uint64_t align) { return allocate(size, align, true); }

// Null is fine for no bytes, which C's own `memcmp` doesn't allow.
int mir2llvm_compare_bytes(const void *first, const void *second, size_t size) {
  return size == 0 ? 0 : memcmp(first, second, size);
}

void mir2llvm_deallocate(void *block, uint64_t size, uint64_t align) {
#ifdef _WIN32
  if (!is_plain(size, align)) {
    _aligned_free(block);
    return;
  }
#endif
  (void)size, (void)align;
  free(block);
}

// If this gives null the old block is as it was. A block of size 0 is only an address with the alignment, for both sizes here.
void *mir2llvm_reallocate(void *block, uint64_t size, uint64_t new_size, uint64_t align) {
  bool fits = new_size <= (uint64_t)INT64_MAX - (align - 1);
  if (fits && is_plain(size, align) && is_plain(new_size, align)) return realloc(block, new_size);
  void *new_block = new_size == 0 ? (void *)(uintptr_t)align : allocate(new_size, align, false);
  if (new_block == NULL) return NULL;
  if (size != 0 && new_size != 0) memcpy(new_block, block, size < new_size ? size : new_size);
  if (size != 0) mir2llvm_deallocate(block, size, align);
  return new_block;
}

// ---- Stopping

// The program gives up, as a panic does in Rattle.
_Noreturn void mir2llvm_abort(void) { abort(); }

// ---- A futex

// Only threads of this process share a word. Each error is a reason to look at the word again: it changed, the time is up, or a
// signal came.
#if defined(__linux__)

long syscall(long number, ...);
int sched_yield(void);

#if defined(__x86_64__)
#define FUTEX 202
#elif defined(__aarch64__)
#define FUTEX 98
#else
#error "no futex for this processor"
#endif
#define WAIT_PRIVATE 128
#define WAKE_PRIVATE 129

struct kernel_time {
  int64_t seconds;
  int64_t nanoseconds;
};

static void sleep_on(uint32_t *word, uint32_t expected, const uint64_t *nanoseconds) {
  struct kernel_time time;
  if (nanoseconds != NULL) {
    time.seconds = (int64_t)(*nanoseconds / 1000000000);
    time.nanoseconds = (int64_t)(*nanoseconds % 1000000000);
  }
  syscall(FUTEX, word, WAIT_PRIVATE, expected, nanoseconds == NULL ? NULL : &time);
}

static void wake_from(uint32_t *word, uint32_t count) {
  syscall(FUTEX, word, WAKE_PRIVATE, count > INT32_MAX ? INT32_MAX : (int)count);
}

static void yield(void) { sched_yield(); }

#elif defined(__APPLE__)

// From `os/os_sync_wait_on_address.h`, which macOS 14.4 and iOS 17.4 have.
__attribute__((weak_import)) int os_sync_wait_on_address(void *address, uint64_t value, size_t size, uint32_t flags);
__attribute__((weak_import)) int os_sync_wait_on_address_with_timeout(void *address, uint64_t value, size_t size, uint32_t flags, uint32_t clock,
                                         uint64_t nanoseconds);
__attribute__((weak_import)) int os_sync_wake_by_address_any(void *address, size_t size, uint32_t flags);
__attribute__((weak_import)) int os_sync_wake_by_address_all(void *address, size_t size, uint32_t flags);
int sched_yield(void);
#define MACH_ABSOLUTE_TIME 32

// Before then, one dispatch semaphore per sleeper. A wake takes the same lock as
// the check and registration, so it can't miss a sleeper between them. Only the
// sleeper removes its stack entry, after a signal or a timeout (possibly both).
void *dispatch_semaphore_create(long value);
long dispatch_semaphore_wait(void *sem, uint64_t deadline);
long dispatch_semaphore_signal(void *sem);
uint64_t dispatch_time(uint64_t when, int64_t delta);
void dispatch_release(void *object);
void os_unfair_lock_lock(uint32_t *lock);
void os_unfair_lock_unlock(uint32_t *lock);

static uint32_t lock; // OS_UNFAIR_LOCK_INIT
static struct sleeper {
  struct sleeper *next;
  uint32_t *word;
  void *sem;
  bool signalled;
} *sleepers;

static bool has_futex(void) {
#ifdef MIR2LLVM_OLD_APPLE
  return false;
#else
  return os_sync_wait_on_address && os_sync_wait_on_address_with_timeout &&
         os_sync_wake_by_address_any && os_sync_wake_by_address_all;
#endif
}

static void park(uint32_t *word, uint32_t expected, const uint64_t *nanoseconds) {
  uint64_t deadline = UINT64_MAX; // DISPATCH_TIME_FOREVER
  if (nanoseconds && *nanoseconds <= INT64_MAX) deadline = dispatch_time(0, (int64_t)*nanoseconds);
  struct sleeper me = {NULL, word, dispatch_semaphore_create(0), false};
  if (me.sem == NULL) abort();
  os_unfair_lock_lock(&lock);
  if (__atomic_load_n(word, __ATOMIC_RELAXED) == expected) {
    me.next = sleepers;
    sleepers = &me;
    os_unfair_lock_unlock(&lock);
    dispatch_semaphore_wait(me.sem, deadline);
    os_unfair_lock_lock(&lock);
    struct sleeper **link = &sleepers;
    while (*link != &me) link = &(*link)->next;
    *link = me.next;
  }
  os_unfair_lock_unlock(&lock);
  dispatch_release(me.sem);
}

static void sleep_on(uint32_t *word, uint32_t expected, const uint64_t *nanoseconds) {
  if (!has_futex()) {
    park(word, expected, nanoseconds);
  } else if (nanoseconds == NULL) {
    os_sync_wait_on_address(word, expected, sizeof *word, 0);
  } else {
    os_sync_wait_on_address_with_timeout(word, expected, sizeof *word, 0, MACH_ABSOLUTE_TIME, *nanoseconds);
  }
}

static void wake_from(uint32_t *word, uint32_t count) {
  if (!has_futex()) {
    os_unfair_lock_lock(&lock);
    for (struct sleeper *it = sleepers; it && count; it = it->next) {
      if (it->word != word || it->signalled) continue;
      it->signalled = true;
      dispatch_semaphore_signal(it->sem);
      count--;
    }
    os_unfair_lock_unlock(&lock);
    return;
  }
  // A wake of more sleepers than asked is one of those that come for no reason.
  if (count == 1) {
    os_sync_wake_by_address_any(word, sizeof *word, 0);
  } else if (count > 1) {
    os_sync_wake_by_address_all(word, sizeof *word, 0);
  }
}

static void yield(void) { sched_yield(); }

#elif defined(_WIN32)

// Visual Studio's linker then finds these for a program that has the static library.
#pragma comment(lib, "synchronization")
int WaitOnAddress(volatile void *address, void *compared, size_t size, uint32_t milliseconds);
void WakeByAddressSingle(void *address);
void WakeByAddressAll(void *address);
int SwitchToThread(void);

static void sleep_on(uint32_t *word, uint32_t expected, const uint64_t *nanoseconds) {
  uint32_t milliseconds = UINT32_MAX;
  if (nanoseconds != NULL) {
    uint64_t rounded = *nanoseconds / 1000000 + (*nanoseconds % 1000000 != 0);
    milliseconds = rounded >= UINT32_MAX ? UINT32_MAX - 1 : (uint32_t)rounded;
  }
  WaitOnAddress(word, &expected, sizeof *word, milliseconds);
}

static void wake_from(uint32_t *word, uint32_t count) {
  if (count == 1) {
    WakeByAddressSingle(word);
  } else if (count > 1) {
    WakeByAddressAll(word);
  }
}

static void yield(void) { SwitchToThread(); }

#else
#error "no futex for this system"
#endif

// Sleeps until a wake, if the word still has this value. It can also return for no reason. As in Rattle, a timeout of zero only
// lets other threads run.
void mir2llvm_wait(void *word, uint32_t expected, uint64_t nanoseconds, bool has_timeout) {
  if (has_timeout && nanoseconds == 0) {
    yield();
    return;
  }
  sleep_on(word, expected, has_timeout ? &nanoseconds : NULL);
}

// Wakes this many of the word's sleepers, or all if there are fewer. Nothing reads the word, which may be gone.
void mir2llvm_wake(void *word, uint32_t count) { wake_from(word, count); }

// ---- Output

#ifdef _WIN32
int _write(int file, const void *bytes, unsigned size);
#else
ptrdiff_t write(int file, const void *bytes, size_t size);
#endif

// Writes to standard output or standard error, and gives the count or a negative error, as Linux does.
int64_t mir2llvm_write(uint32_t file, const void *bytes, uint64_t size) {
  const int64_t bad_descriptor = -9, io = -5;
  if (size == 0) return 0;
  if (file != 1 && file != 2) return bad_descriptor;
#ifdef _WIN32
  int64_t count = _write((int)file, bytes, size > INT32_MAX ? INT32_MAX : (unsigned)size);
#else
  int64_t count = write((int)file, bytes, size);
#endif
  return count < 0 ? io : count;
}

// ---- Functions by their address

// A function of C's and what it wants to get, as a crate has the two in one `repr(C)` struct.
struct mir2llvm_callback {
  void (*function)(void *context);
  void *context;
};

// Calls such a function, and does nothing without one. MIR has it only as an address, so a crate that takes one from C declares this
// to call it. No proof covers what that does, or on which thread.
void mir2llvm_call(const struct mir2llvm_callback *it) {
  if (it->function != NULL) it->function(it->context);
}

// ---- Tests

// Stops at a fact that doesn't hold. Only a module that was translated with `is_checked` calls it.
void mir2llvm_holds(bool condition) {
  static const char message[] = "mir2llvm: a fact doesn't hold\n";
  if (condition) return;
  mir2llvm_write(2, message, sizeof message - 1);
  abort();
}
