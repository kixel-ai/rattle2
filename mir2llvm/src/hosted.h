// Written by `hosted::header` in mir2llvm/src/hosted.rs. A test says how to write it again.
#pragma once
#include <stdbool.h>
#include <stddef.h>

// What a program calls.
extern const void *const *mir2llvm_inputs;
void *mir2llvm_map_pages(size_t);
void mir2llvm_unmap_pages(void *, size_t);
void *mir2llvm_remap_pages(void *, size_t, size_t);
bool mir2llvm_spawn(void *, void *, size_t);
long mir2llvm_sys_bind(unsigned, const void *, unsigned);
long mir2llvm_sys_clock_gettime(unsigned, void *);
long mir2llvm_sys_close(unsigned);
long mir2llvm_sys_fcntl_getfd(unsigned, unsigned);
long mir2llvm_sys_fdatasync(unsigned);
long mir2llvm_sys_fstat(unsigned, void *);
long mir2llvm_sys_fsync(unsigned);
long mir2llvm_sys_ftruncate(unsigned, size_t);
long mir2llvm_sys_getdents64(unsigned, void *, unsigned);
long mir2llvm_sys_lseek(unsigned, size_t, unsigned);
long mir2llvm_sys_lstat(const char *, void *, size_t);
long mir2llvm_sys_mkdir(const char *, unsigned, size_t);
long mir2llvm_sys_nanosleep(const void *, void *);
long mir2llvm_sys_newfstatat(unsigned, const char *, void *, unsigned, size_t);
long mir2llvm_sys_open(const char *, unsigned, unsigned, size_t);
long mir2llvm_sys_openat(unsigned, const char *, unsigned, unsigned, size_t);
long mir2llvm_sys_pipe2(void *, unsigned);
long mir2llvm_sys_pread64(unsigned, void *, size_t, size_t);
long mir2llvm_sys_pwrite64(unsigned, const void *, size_t, size_t);
long mir2llvm_sys_read(unsigned, void *, size_t);
long mir2llvm_sys_readv(unsigned, void *, size_t);
long mir2llvm_sys_renameat2(unsigned, const char *, unsigned, const char *, unsigned, size_t, size_t);
long mir2llvm_sys_report(const void *, size_t);
long mir2llvm_sys_sched_getaffinity(unsigned, unsigned, void *);
long mir2llvm_sys_sendmsg(unsigned, const void *, unsigned);
long mir2llvm_sys_recvmsg(unsigned, void *, unsigned);
long mir2llvm_sys_setsockopt_nodelay(unsigned, unsigned, unsigned, const void *, unsigned);
long mir2llvm_sys_setsockopt_reuseaddr(unsigned, unsigned, unsigned, const void *, unsigned);
long mir2llvm_sys_socket(unsigned, unsigned, unsigned);
long mir2llvm_sys_socketpair(unsigned, unsigned, unsigned, void *);
long mir2llvm_sys_statx(unsigned, const char *, unsigned, unsigned, void *, size_t);
long mir2llvm_sys_unlinkat(unsigned, const char *, unsigned, size_t);
long mir2llvm_sys_write(unsigned, const void *, size_t);
long mir2llvm_sys_writev(unsigned, const void *, size_t);
long mir2llvm_sys_prctl_set_no_new_privs(unsigned, size_t, size_t, size_t, size_t);

// What a program has for C. A function pointer of Rattle's has LLVM's fastcc, so C only passes it on.
int mir2llvm_main(void);
void mir2llvm_run(void *, void *);
void mir2llvm_destroy_locals(void);

// What the program's code needs of the processor besides its target's baseline, as bits of the list for its architecture.
extern const unsigned mir2llvm_features;

// For each feature: its bit, a name for C and LLVM's name.
#define MIR2LLVM_X64_FEATURES(X) \
  X(0, sse3, "sse3") \
  X(1, ssse3, "ssse3") \
  X(2, sse4_1, "sse4.1") \
  X(3, sse4_2, "sse4.2") \
  X(4, popcnt, "popcnt") \
  X(5, lzcnt, "lzcnt") \
  X(6, movbe, "movbe") \
  X(7, bmi, "bmi") \
  X(8, bmi2, "bmi2") \
  X(9, pclmul, "pclmul") \
  X(10, aes, "aes") \
  X(11, sha, "sha") \
  X(12, avx, "avx") \
  X(13, f16c, "f16c") \
  X(14, fma, "fma") \
  X(15, avx2, "avx2")
#define MIR2LLVM_ARM64_FEATURES(X) \
  X(0, aes, "aes") \
  X(1, sha2, "sha2")
