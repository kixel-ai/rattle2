// Stand in for the three wrappers emitted by hosted.rs. Unlike std::thread's worker,
// this leaves its thread locals entirely to the runtime.
#include "hosted.c"
#include <assert.h>
#include <stdio.h>
#include <sys/uio.h>
#include <sys/wait.h>
#ifdef __linux__
#include <dirent.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/prctl.h>
#include <sys/socket.h>
#include <sys/un.h>
#endif
#ifdef __linux__
#include <sys/sysmacros.h>
#endif

// Rattle passes Linux x86-64 constants even on Darwin.
#define CWD ((unsigned)-100)

struct done_state {
  pthread_mutex_t mutex;
  pthread_cond_t condition;
  unsigned complete;
};
static struct done_state done;
static _Thread_local bool worker;
static const size_t requested = 12 * 1024 * 1024 + 1;

void mir2llvm_run(void *entry, void *argument) {
  assert(entry == &done && (argument == &done || !argument));
  worker = true;
#ifdef __APPLE__
  size_t stack = pthread_get_stacksize_np(pthread_self());
#else
  pthread_attr_t attr;
  assert(!pthread_getattr_np(pthread_self(), &attr));
  size_t stack;
  assert(!pthread_attr_getstacksize(&attr, &stack));
  assert(!pthread_attr_destroy(&attr));
#endif
  long page = sysconf(_SC_PAGESIZE);
  if (argument == &done) {
    assert(stack >= (requested + page - 1) / page * page);
#ifndef __APPLE__
    // Darwin reports extra bytes above the page-rounded request.
    assert(stack % page == 0);
#endif
  } else {
#ifdef __APPLE__
    assert(stack >= 8 * 1024 * 1024);
#endif
  }
}

void mir2llvm_destroy_locals(void) {
  if (worker) {
    puts("worker exit");
    assert(!pthread_mutex_lock(&done.mutex));
    ++done.complete;
    assert(!pthread_cond_signal(&done.condition));
    assert(!pthread_mutex_unlock(&done.mutex));
  } else {
    puts("main exit");
  }
}

// Not a macro, as one that lists the features can't be inside another.
#define BIT(bit, name, text) | 1u << bit
enum { ALL_FEATURES = 0 FEATURES(BIT) };
#undef BIT
// A program of ours has what it was compiled for here.
const unsigned mir2llvm_features = 0;

#if defined(__x86_64__)
static unsigned x64(const char *names) {
  unsigned all = 0;
#define NAMED(bit, name, text) if (strstr(names, " " text " ")) all |= 1u << bit;
  MIR2LLVM_X64_FEATURES(NAMED)
#undef NAMED
  return all;
}

static void probes(void) {
  const struct processor full = {~0u, ~0u, ~0u, 7};
  assert(features(full) == ALL_FEATURES);
  assert(!features((struct processor){0}));
  // Each bit of CPUID by itself, and what goes without it.
  const struct {
    unsigned leaf1_ecx, leaf7_ebx, extended_ecx;
    const char *names;
  } bits[] = {
      {1u << 0, 0, 0, " sse3 "},     {1u << 1, 0, 0, " pclmul "}, {1u << 9, 0, 0, " ssse3 "}, {1u << 12, 0, 0, " fma "},
      {1u << 19, 0, 0, " sse4.1 "},  {1u << 20, 0, 0, " sse4.2 "}, {1u << 22, 0, 0, " movbe "}, {1u << 23, 0, 0, " popcnt "},
      {1u << 25, 0, 0, " aes "},     {1u << 28, 0, 0, " avx f16c fma avx2 "}, {1u << 29, 0, 0, " f16c "},
      {0, 1u << 3, 0, " bmi "},      {0, 1u << 5, 0, " avx2 "}, {0, 1u << 8, 0, " bmi2 "}, {0, 1u << 29, 0, " sha "},
      {0, 0, 1u << 5, " lzcnt "},
  };
  unsigned seen = 0;
  for (size_t i = 0; i < sizeof bits / sizeof *bits; ++i) {
    struct processor it = full;
    it.leaf1_ecx &= ~bits[i].leaf1_ecx;
    it.leaf7_ebx &= ~bits[i].leaf7_ebx;
    it.extended_ecx &= ~bits[i].extended_ecx;
    assert(features(it) == (ALL_FEATURES & ~x64(bits[i].names)));
    seen |= x64(bits[i].names);
  }
  assert(seen == ALL_FEATURES);
  // A system that saves no YMM registers, or only says so of one half of them.
  for (unsigned xcr0 = 0; xcr0 < 6; ++xcr0) {
    struct processor it = full;
    it.xcr0 = xcr0;
    assert(features(it) == (ALL_FEATURES & ~x64(" avx f16c fma avx2 ")));
  }
  // The compiler's own runtime asks this host too.
  unsigned own = features(processor());
  __builtin_cpu_init();
#define AGREES(bit, name, text) assert((own >> bit & 1) == !!__builtin_cpu_supports(text));
  MIR2LLVM_X64_FEATURES(AGREES)
#undef AGREES
}
#else
static void probes(void) {
  assert(features((struct processor){true, true, true, true}) == ALL_FEATURES && ALL_FEATURES == 3);
  assert(features((struct processor){true, true, false, false}) == 1);
  assert(features((struct processor){false, false, true, true}) == 2);
  // Half of what LLVM has in one feature is none of it.
  assert(!features((struct processor){true, false, true, false}));
  assert(!features((struct processor){false, true, false, true}));
#ifdef __APPLE__
  assert(!says("hw.optional.arm.FEAT_NO_SUCH"));
  // Each Mac with Apple Silicon has them.
  assert(features(processor()) == ALL_FEATURES);
#endif
}
#endif

// What `require` does to a process, whose standard error it gives.
static int required(unsigned needed, unsigned found, char *said, size_t size) {
  int ends[2], status;
  assert(!pipe(ends) && !fflush(stdout));
  pid_t child = fork();
  assert(child >= 0);
  if (!child) {
    dup2(ends[1], STDERR_FILENO);
    require(needed, found);
    _exit(0);
  }
  close(ends[1]);
  size_t count = 0;
  for (ssize_t n; (n = read(ends[0], said + count, size - 1 - count)) > 0;) count += n;
  said[count] = 0;
  close(ends[0]);
  assert(waitpid(child, &status, 0) == child && WIFEXITED(status));
  return WEXITSTATUS(status);
}

static void guard(void) {
  char said[512];
  assert(required(0, 0, said, sizeof said) == 0 && !*said);
  assert(required(ALL_FEATURES, ALL_FEATURES, said, sizeof said) == 0 && !*said);
  // One that the program doesn't need is no reason to stop.
  assert(required(1, 1, said, sizeof said) == 0 && !*said);
#define START "this program is compiled for processor features that this host lacks: "
#define EACH(bit, name, text) \
  assert(required(ALL_FEATURES, ALL_FEATURES & ~(1u << bit), said, sizeof said) == EXIT_FAILURE); \
  assert(!strcmp(said, START text "\n"));
  FEATURES(EACH)
#undef EACH
#define EVERY(bit, name, text) text ", "
  assert(required(~0u, 0, said, sizeof said) == EXIT_FAILURE);
  assert(!strcmp(said, START FEATURES(EVERY) "unknown\n"));
#undef EVERY
  assert(required(1u << 31, ALL_FEATURES, said, sizeof said) == EXIT_FAILURE);
  assert(!strcmp(said, START "unknown\n"));
}

static void flags(void) {
#ifdef __APPLE__
  assert(open_flags(0040000) == 0);
  assert(open_flags(0100000) == 0);
  assert(open_flags(0100 | 0200 | 01000 | 02000 | 04000) == (O_CREAT | O_EXCL | O_TRUNC | O_APPEND | O_NONBLOCK));
  assert(mir2llvm_sys_openat(CWD, "file", 010000000, 0, 5) == -EINVAL);
  assert(mir2llvm_sys_openat(-2, "file", 0, 0, 5) == -EBADF);
  assert(linux_errno(EAGAIN) == 11 && linux_errno(EDEADLK) == 35);
  assert(linux_errno(ENAMETOOLONG) == 36 && linux_errno(ENOTEMPTY) == 39);
  assert(linux_errno(ENOSYS) == 38 && linux_errno(ENOMSG) == 42);
  assert(linux_errno(EOVERFLOW) == 75 && linux_errno(ENOTSUP) == 95 && linux_errno(EOPNOTSUPP) == 95);
#else
  assert(open_flags(0040000) == O_DIRECT);
  assert(open_flags(0100000) == O_LARGEFILE);
#endif
  assert(open_flags(0200000 | 02000000) == (O_DIRECTORY | O_CLOEXEC));
  assert(open_flags(0400000) == O_NOFOLLOW);
  assert(!symlink("file", "link"));
  assert(mir2llvm_sys_openat(CWD, "link", 0400000, 0, 5) == -40);
  assert(mir2llvm_sys_openat(CWD, "file", 0200000, 0, 5) == -20);
}

static uint64_t word(const unsigned char *p) {
  uint64_t value;
  memcpy(&value, p, sizeof value);
  return value;
}

static void statx_checks(int fd, const unsigned char *status, const struct stat *own) {
  unsigned char bytes[258] = {0};
  unsigned char *out = bytes + 1;
  assert(!mir2llvm_sys_statx(CWD, "file", 0, 0xfff, out, 5));
  assert((word(out) & 0x7ff) == 0x7ff && (uint32_t)word(out + 16) == 2);
  assert((uint16_t)word(out + 28) == own->st_mode);
  assert(word(out + 32) == own->st_ino && word(out + 40) == 567);
  assert(word(out + 112) == word(status + 88) && (uint32_t)word(out + 120) == word(status + 96));
  assert((uint32_t)word(out + 136) == (uint32_t)major(own->st_dev));
  assert((uint32_t)(word(out + 136) >> 32) == (uint32_t)minor(own->st_dev));
  assert(!bytes[0] && !bytes[257]);
  assert(!mir2llvm_sys_statx(fd, "", 0x1000, 0xfff, out, 1));
  assert(word(out + 40) == 567);
  assert(!mir2llvm_sys_statx(CWD, "link", 0x100, 0xfff, out, 5));
  assert(S_ISLNK(word(out + 28)));
  assert(mir2llvm_sys_statx(CWD, "file", 0, 0x80000000, out, 5) == -EINVAL);
}

static void io_checks(void) {
  int fd = (int)mir2llvm_sys_openat(CWD, "io", 0100 | 01000 | 2, 0600, 3);
  assert(fd >= 0);
  const char first[] = "abcdef";
  assert(mir2llvm_sys_write(fd, first, sizeof first - 1) == 6);
  assert(mir2llvm_sys_fsync(fd) == 0);
  assert(mir2llvm_sys_fdatasync(fd) == 0);
  assert(mir2llvm_sys_lseek(fd, 0, 0) == 0);
  char bytes[8] = {0};
  assert(mir2llvm_sys_read(fd, bytes, 6) == 6 && !memcmp(bytes, first, 6));
  assert(mir2llvm_sys_pwrite64(fd, "XY", 2, 1) == 2);
  memset(bytes, 0, sizeof bytes);
  assert(mir2llvm_sys_pread64(fd, bytes, 6, 0) == 6 && !memcmp(bytes, "aXYdef", 6));
  struct iovec output[] = {{.iov_base = (void *)"g", .iov_len = 1}, {.iov_base = (void *)"h", .iov_len = 1}};
  assert(mir2llvm_sys_writev(fd, output, 2) == 2);
  assert(mir2llvm_sys_lseek(fd, 0, 0) == 0);
  struct iovec input[] = {{.iov_base = bytes, .iov_len = 4}, {.iov_base = bytes + 4, .iov_len = 4}};
  memset(bytes, 0, sizeof bytes);
  assert(mir2llvm_sys_readv(fd, input, 2) == 8 && !memcmp(bytes, "aXYdefgh", 8));
  int pipe_fds[2];
#ifdef __linux__
  assert(mir2llvm_sys_pipe2(pipe_fds, 0200000) == -EINVAL);
  assert(!mir2llvm_sys_pipe2(pipe_fds, O_CLOEXEC | 0040000));
  assert(fcntl(pipe_fds[1], F_GETFL) & O_DIRECT);
  assert(fcntl(pipe_fds[0], F_GETFD) & FD_CLOEXEC);
  assert(fcntl(pipe_fds[1], F_GETFD) & FD_CLOEXEC);
#else
  assert(mir2llvm_sys_pipe2(pipe_fds, 0040000) == -EINVAL);
  assert(!mir2llvm_sys_pipe2(pipe_fds, 02000000));
  assert(fcntl(pipe_fds[0], F_GETFD) & FD_CLOEXEC);
  assert(fcntl(pipe_fds[1], F_GETFD) & FD_CLOEXEC);
#endif
  assert(write(pipe_fds[1], "pipe", 4) == 4);
  char pipe_first[4] = {0}, pipe_second[4] = {0};
  struct iovec pipe_input[] = {{.iov_base = pipe_first, .iov_len = 4},
                               {.iov_base = pipe_second, .iov_len = 4}};
  assert(mir2llvm_sys_readv(pipe_fds[0], pipe_input, 2) == 4);
  assert(!memcmp(pipe_first, "pipe", 4) && pipe_second[0] == 0);
  assert(!mir2llvm_sys_close(pipe_fds[0]) && !mir2llvm_sys_close(pipe_fds[1]));
#ifdef __APPLE__
  assert(mir2llvm_sys_lseek(fd, 0, 3) == 0);
  assert(mir2llvm_sys_lseek(fd, 0, 4) == 8);
  assert(mir2llvm_sys_readv(fd, NULL, 0) == 0);
  assert(mir2llvm_sys_writev(-1, NULL, 0) == -EBADF);
  assert(mir2llvm_sys_readv(fd, NULL, IOV_MAX + 1) == -EINVAL);
  // Exercise Darwin's transfer limit with a virtual mapping and an eight-byte file.
  size_t size = (size_t)INT_MAX + 1;
  char *large = mir2llvm_map_pages(size);
  assert(large);
  assert(mir2llvm_sys_pread64(fd, large, size, 0) == 8 && !memcmp(large, "aXYdefgh", 8));
  struct iovec wide[] = {{.iov_base = bytes, .iov_len = 0}, {.iov_base = large, .iov_len = size}};
  assert(!mir2llvm_sys_lseek(fd, 0, SEEK_SET));
  assert(mir2llvm_sys_readv(fd, wide, 2) == 8);
  assert(!mir2llvm_sys_lseek(fd, 0, SEEK_SET));
  wide[0].iov_len = 4;
  memset(bytes, 0, sizeof bytes);
  assert(mir2llvm_sys_readv(fd, wide, 2) == 4 && !memcmp(bytes, "aXYd", 4));
  mir2llvm_unmap_pages(large, size);
#endif
  assert(mir2llvm_sys_ftruncate(fd, 5) == 0);
  assert(!mir2llvm_sys_close(fd));
  assert(!mir2llvm_sys_unlinkat(CWD, "io", 0, 3));
}

static void directory_checks(void) {
  int stream = (int)mir2llvm_sys_open("/dev/null", 0x102, 0, sizeof "/dev/null");
  assert(stream >= 0 && mir2llvm_sys_fcntl_getfd(stream, 1) == 0);
  assert(fcntl(stream, F_SETFD, FD_CLOEXEC) == 0);
  assert(mir2llvm_sys_fcntl_getfd(stream, 1) == 1);
  assert(mir2llvm_sys_fcntl_getfd(stream, 2) == -EINVAL);
  assert(!mir2llvm_sys_close(stream));
  assert(mir2llvm_sys_fcntl_getfd(stream, 1) == -EBADF);

  unsigned invalid = (unsigned)INT_MAX + 1;
  assert(mir2llvm_sys_fcntl_getfd(invalid, 1) == -EBADF);
  unsigned char out[256];
  assert(mir2llvm_sys_openat(invalid, "/", 0, 0, 2) == -EBADF);
  assert(mir2llvm_sys_newfstatat(invalid, "/", out, 0, 2) == -EBADF);
  assert(mir2llvm_sys_statx(invalid, "/", 0, 0xfff, out, 2) == -EBADF);
  assert(mir2llvm_sys_getdents64(invalid, out, sizeof out) == -EBADF);
  assert(mir2llvm_sys_lseek(invalid, 0, SEEK_CUR) == -EBADF);
  assert(mir2llvm_sys_read(invalid, out, 1) == -EBADF);
  assert(mir2llvm_sys_write(invalid, out, 1) == -EBADF);
  assert(mir2llvm_sys_readv(invalid, NULL, 0) == -EBADF);
  assert(mir2llvm_sys_writev(invalid, NULL, 0) == -EBADF);
  assert(mir2llvm_sys_pread64(invalid, out, 1, 0) == -EBADF);
  assert(mir2llvm_sys_pwrite64(invalid, out, 1, 0) == -EBADF);
  assert(mir2llvm_sys_ftruncate(invalid, 0) == -EBADF);
  assert(mir2llvm_sys_fsync(invalid) == -EBADF);
  assert(mir2llvm_sys_fdatasync(invalid) == -EBADF);
  assert(mir2llvm_sys_fstat(invalid, out) == -EBADF);
  assert(mir2llvm_sys_close(invalid) == -EBADF);
  assert(!mir2llvm_sys_mkdir("many", 0700, 5));
  assert(mir2llvm_sys_unlinkat(CWD, "many", 0, 5) == -21);
  int dir = (int)mir2llvm_sys_openat(CWD, "many", 0200000, 0, 5);
  assert(dir >= 0);
  char name[8];
  for (unsigned index = 0; index != 128; ++index) {
    snprintf(name, sizeof name, "a%03u", index);
    int child = (int)mir2llvm_sys_openat(dir, name, 0100 | 2, 0600, 5);
    assert(child >= 0 && !mir2llvm_sys_close(child));
  }
  // A 24-byte record fits once. The trailing byte forces a lookahead on the next record.
  unsigned char bytes[27] = {0}, *record = bytes + 1;
  char first[5], second[5];
  assert(!mir2llvm_sys_lseek(dir, 0, SEEK_CUR));
  // A read too small for any record returns none, so the position still names the first one.
  // Linux file systems may spell that as the record's own cookie: XFS moves from 0, tmpfs doesn't.
  assert(mir2llvm_sys_getdents64(dir, record, 1) == -EINVAL);
  long start = mir2llvm_sys_lseek(dir, 0, SEEK_CUR);
#ifdef __APPLE__
  assert(!start);
#else
  assert(start >= 0);
#endif
  assert(mir2llvm_sys_getdents64(dir, record, 25) == 24);
  memcpy(first, record + 19, sizeof first);
  for (unsigned index = 0; index != 2; ++index) {
    long position = index ? start : 0;
    assert(mir2llvm_sys_lseek(dir, position, SEEK_SET) == position);
    assert(mir2llvm_sys_getdents64(dir, record, 25) == 24 && !strcmp((char *)record + 19, first));
  }
  long resume = word(record + 8);
  assert(mir2llvm_sys_lseek(dir, 0, SEEK_CUR) == resume);
  assert(resume != 0 && mir2llvm_sys_getdents64(dir, record, 25) == 24);
  memcpy(second, record + 19, sizeof second);
  assert(mir2llvm_sys_lseek(dir, resume, SEEK_SET) == resume);
  assert(mir2llvm_sys_lseek(dir, 0, SEEK_CUR) == resume);
  assert(mir2llvm_sys_getdents64(dir, record, 25) == 24 && !strcmp((char *)record + 19, second));
  assert(!mir2llvm_sys_lseek(dir, 0, SEEK_SET));
  bool seen[128] = {false};
  unsigned entries = 0;
  for (;;) {
    long count = mir2llvm_sys_getdents64(dir, record, 25);
    if (!count) break;
    assert(count == 24 && (uint16_t)word(record + 16) == 24);
    assert(word(record) && !bytes[0] && !bytes[26] && !record[23]);
    const char *item = (const char *)record + 19;
    if (!strcmp(item, ".") || !strcmp(item, "..")) continue;
    unsigned number;
    assert(sscanf(item, "a%3u", &number) == 1 && number < 128);
    snprintf(name, sizeof name, "a%03u", number);
    assert(!strcmp(item, name) && !seen[number]);
    assert(record[18] == 8 || record[18] == 0); // DT_REG or DT_UNKNOWN
    seen[number] = true;
    ++entries;
  }
  assert(entries == 128);
  assert(!mir2llvm_sys_lseek(dir, 0, SEEK_SET));
  assert(mir2llvm_sys_getdents64(dir, record, 24) == 24);
  assert(!mir2llvm_sys_close(dir));
  assert(mir2llvm_sys_getdents64(dir, record, 24) == -EBADF);
  dir = mir2llvm_sys_openat(CWD, "many", 0200000, 0, 5);
  assert(dir >= 0);
  for (unsigned index = 0; index != 128; ++index) {
    snprintf(name, sizeof name, "a%03u", index);
    assert(!mir2llvm_sys_unlinkat(dir, name, 0, 5));
  }
  assert(!mir2llvm_sys_close(dir));
  assert(!mir2llvm_sys_unlinkat(CWD, "many", 0x200, 5));
}

static void rename_checks(void) {
  assert(!mir2llvm_sys_mkdir("left", 0700, 5));
  assert(!mir2llvm_sys_mkdir("right", 0700, 6));
  int left = (int)mir2llvm_sys_openat(CWD, "left", 0200000, 0, 5);
  int right = (int)mir2llvm_sys_openat(CWD, "right", 0200000, 0, 6);
  assert(left >= 0 && right >= 0);
  int a = (int)mir2llvm_sys_openat(left, "a", 0100 | 2, 0600, 2);
  int b = (int)mir2llvm_sys_openat(right, "b", 0100 | 2, 0600, 2);
  assert(a >= 0 && b >= 0);
  assert(!mir2llvm_sys_ftruncate(a, 17));
  assert(!mir2llvm_sys_close(a) && !mir2llvm_sys_close(b));
  assert(mir2llvm_sys_renameat2(left, "a", right, "b", 1, 2, 2) == -17);
  assert(!mir2llvm_sys_renameat2(left, "a", right, "b", 2, 2, 2));
  assert(mir2llvm_sys_renameat2(left, "a", right, "c", 3, 2, 2) == -22);
  unsigned char status[144];
  assert(!mir2llvm_sys_newfstatat(right, "b", status, 0, 2) && word(status + 48) == 17);
  assert(!mir2llvm_sys_newfstatat(left, "a", status, 0, 2) && word(status + 48) == 0);
  assert(!mir2llvm_sys_renameat2(left, "a", right, "c", 1, 2, 2));
  assert(!mir2llvm_sys_renameat2(right, "c", left, "d", 0, 2, 2));
  assert(!mir2llvm_sys_unlinkat(right, "b", 0, 2));
  assert(!mir2llvm_sys_unlinkat(left, "d", 0, 2));
  assert(!mir2llvm_sys_close(left) && !mir2llvm_sys_close(right));
  assert(!mir2llvm_sys_unlinkat(CWD, "left", 0x200, 5));
  assert(!mir2llvm_sys_unlinkat(CWD, "right", 0x200, 6));
}


#ifdef __linux__
static unsigned open_fd_count(void) {
  DIR *directory = opendir("/proc/self/fd");
  assert(directory);
  unsigned count = 0;
  while (readdir(directory)) ++count;
  assert(!closedir(directory));
  return count - 2; // Skip . and ..
}

static void linux_socket_checks(void) {
  unsigned before = open_fd_count();
  int pair[2];
  assert(mir2llvm_sys_socketpair(AF_UNIX, SOCK_STREAM, 0, pair) == 0);

  int stream = (int)mir2llvm_sys_socket(AF_UNIX, SOCK_STREAM, 0);
  assert(stream >= 0);
  struct sockaddr_un address = {.sun_family = AF_UNIX};
  strcpy(address.sun_path, "mir2llvm-socket");
  unlink(address.sun_path);
  unsigned address_size = (unsigned)(offsetof(struct sockaddr_un, sun_path) + strlen(address.sun_path) + 1);
  assert(mir2llvm_sys_bind(stream, &address, address_size) == 0);
  int one = 1;
  assert(mir2llvm_sys_setsockopt_reuseaddr(stream, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one) == 0);
  int tcp = (int)mir2llvm_sys_socket(AF_INET, SOCK_STREAM, 0);
  assert(tcp >= 0);
  assert(mir2llvm_sys_setsockopt_nodelay(tcp, IPPROTO_TCP, TCP_NODELAY, &one, sizeof one) == 0);

  int passed = open("/dev/null", O_RDONLY | O_CLOEXEC);
  assert(passed >= 0);
  char byte = 'x';
  struct iovec outgoing_iov = {.iov_base = &byte, .iov_len = 1};
  unsigned char outgoing_control[CMSG_SPACE(sizeof passed)] = {0};
  struct msghdr outgoing = {
      .msg_iov = &outgoing_iov, .msg_iovlen = 1,
      .msg_control = outgoing_control, .msg_controllen = sizeof outgoing_control,
  };
  struct cmsghdr *outgoing_header = CMSG_FIRSTHDR(&outgoing);
  outgoing_header->cmsg_len = CMSG_LEN(sizeof passed);
  outgoing_header->cmsg_level = SOL_SOCKET;
  outgoing_header->cmsg_type = SCM_RIGHTS;
  memcpy(CMSG_DATA(outgoing_header), &passed, sizeof passed);
  assert(mir2llvm_sys_sendmsg(pair[0], &outgoing, 0) == 1);

  char received_byte = 0;
  struct iovec incoming_iov = {.iov_base = &received_byte, .iov_len = 1};
  unsigned char incoming_control[CMSG_SPACE(sizeof(int))] = {0};
  struct msghdr incoming = {
      .msg_iov = &incoming_iov, .msg_iovlen = 1,
      .msg_control = incoming_control, .msg_controllen = sizeof incoming_control,
  };
  assert(mir2llvm_sys_recvmsg(pair[1], &incoming, MSG_CMSG_CLOEXEC) == 1);
  struct cmsghdr *incoming_header = CMSG_FIRSTHDR(&incoming);
  int received = -1;
  memcpy(&received, CMSG_DATA(incoming_header), sizeof received);
  assert(received >= 0 && received_byte == byte && (fcntl(received, F_GETFD) & FD_CLOEXEC));
  assert(!mir2llvm_sys_close(received));
  assert(!close(passed));

  unsigned before_truncated = open_fd_count();
  int extra[4];
  for (unsigned index = 0; index != 4; ++index) {
    extra[index] = open("/dev/null", O_RDONLY | O_CLOEXEC);
    assert(extra[index] >= 0);
  }
  unsigned char two_control[CMSG_SPACE(sizeof extra)] = {0};
  struct msghdr two_outgoing = {
      .msg_iov = &outgoing_iov, .msg_iovlen = 1,
      .msg_control = two_control, .msg_controllen = sizeof two_control,
  };
  struct cmsghdr *two_header = CMSG_FIRSTHDR(&two_outgoing);
  two_header->cmsg_len = CMSG_LEN(sizeof extra);
  two_header->cmsg_level = SOL_SOCKET;
  two_header->cmsg_type = SCM_RIGHTS;
  memcpy(CMSG_DATA(two_header), extra, sizeof extra);
  assert(mir2llvm_sys_sendmsg(pair[0], &two_outgoing, 0) == 1);
  unsigned char tiny_control[CMSG_SPACE(0)] = {0};
  incoming.msg_control = tiny_control;
  incoming.msg_controllen = sizeof tiny_control;
  assert(mir2llvm_sys_recvmsg(pair[1], &incoming, MSG_CMSG_CLOEXEC) == 1);
  assert(incoming.msg_flags & MSG_CTRUNC);
  for (unsigned index = 0; index != 4; ++index) assert(!close(extra[index]));
  assert(mir2llvm_sys_recvmsg(-1, &incoming, 0) == -EBADF);
  assert(open_fd_count() == before_truncated);

  pid_t child = fork();
  assert(child >= 0);
  if (!child) _exit(mir2llvm_sys_prctl_set_no_new_privs(38, 1, 0, 0, 0) == 0 ? 0 : 1);
  int status;
  assert(waitpid(child, &status, 0) == child && WIFEXITED(status) && !WEXITSTATUS(status));
  assert(!mir2llvm_sys_close(pair[0]) && !mir2llvm_sys_close(pair[1]));
  assert(!mir2llvm_sys_close(stream) && !mir2llvm_sys_close(tcp));
  assert(!unlink(address.sun_path));
  assert(open_fd_count() == before);
}
#else
static void linux_socket_checks(void) {}
#endif

static void metadata(void) {
  int fd = open("file", O_CREAT | O_RDWR, 0600);
  assert(fd >= 0);
  assert(!ftruncate(fd, 567));
  assert(!link("file", "alias"));
  flags();
  struct stat own;
  assert(!fstat(fd, &own));
  unsigned char bytes[146] = {0};
  unsigned char *out = bytes + 1;
  assert(mir2llvm_sys_fstat(fd, out) == 0);
  assert(word(out + 8) == own.st_ino);
#ifdef __APPLE__
  uint64_t low = minor(own.st_dev);
  assert(word(out) == ((uint64_t)major(own.st_dev) << 8 | (low & 255) | ((low & ~255ull) << 12)));
#else
  assert(word(out) == own.st_dev);
#endif
  assert(word(out + 16) == 2 && (uint32_t)word(out + 24) == own.st_mode);
  assert(word(out + 48) == 567 && word(out + 56) == (uint64_t)own.st_blksize);
#ifdef __APPLE__
  assert(word(out + 88) == (uint64_t)own.st_mtimespec.tv_sec && word(out + 96) == (uint64_t)own.st_mtimespec.tv_nsec);
#else
  assert(word(out + 88) == (uint64_t)own.st_mtim.tv_sec && word(out + 96) == (uint64_t)own.st_mtim.tv_nsec);
#endif
  assert(word(out + 136) == 0 && bytes[0] == 0 && bytes[145] == 0);
  statx_checks(fd, out, &own);
  unsigned char other[144];
  assert(!mir2llvm_sys_newfstatat(fd, "", other, 0x1000, 1));
  assert(!memcmp(out, other, sizeof other));
  assert(!mir2llvm_sys_close(fd));
  assert(!mir2llvm_sys_newfstatat(CWD, "link", other, 0, 5));
  assert(!memcmp(out, other, sizeof other));
  assert(!mir2llvm_sys_lstat("link", other, 5));
  assert(S_ISLNK(word(other + 24)));
  assert(mir2llvm_sys_fstat(-1, out) == -EBADF);
  assert(!mir2llvm_sys_newfstatat(CWD, "link", other, 0x100, 5) && S_ISLNK(word(other + 24)));
}

int mir2llvm_main(void) {
  const void *const *b = mir2llvm_inputs;
  const char *const *argv = b[3];
  const char *const *env = b[4];
  assert(!strcmp(argv[1], "two words"));
  assert(!argv[2] && b[0] == argv[0] && b[1] == argv[1] + strlen(argv[1]) + 1);
  assert(env == argv + 3 && b[1] == env[0] && !strcmp(env[0], "HOSTED=a=b"));
  assert(!env[1] && b[5] == env + 2 && b[2] == env[0] + strlen(env[0]) + 1);
  probes();
  guard();
  metadata();
  io_checks();
  linux_socket_checks();
  directory_checks();
  rename_checks();
  struct timespec now, left = {0, 0};
  assert(!mir2llvm_sys_clock_gettime(0, &now));
  assert(!mir2llvm_sys_clock_gettime(1, &now));
#ifdef __APPLE__
  assert(!mir2llvm_sys_clock_gettime(4, &now));
#endif
  assert(!mir2llvm_sys_nanosleep(&left, NULL));
  assert(!mir2llvm_sys_report("", 0));
  unsigned char mask[1024];
  long count = mir2llvm_sys_sched_getaffinity(0, sizeof mask, mask);
  assert(count > 0 && count <= (long)sizeof mask);
  assert(mir2llvm_sys_sched_getaffinity(0, 1, mask) == -EINVAL);
#ifdef __APPLE__
  long cpus = sysconf(_SC_NPROCESSORS_ONLN);
  assert(count == (cpus + 63) / 64 * 8);
  for (long bit = 0; bit < count * 8; ++bit) assert(((mask[bit / 8] >> (bit % 8)) & 1) == (bit < cpus));
#endif
  size_t page = sysconf(_SC_PAGESIZE);
  unsigned char *p = mir2llvm_map_pages(page);
  assert(p && !p[0]);
  p[0] = 123;
#ifdef __APPLE__
  assert(mir2llvm_remap_pages(p, page, page - 1) == p && p[0] == 123);
  assert(!mir2llvm_remap_pages(p, page, SIZE_MAX) && p[0] == 123);
#else
  assert(!mir2llvm_remap_pages(p, page, page - 1) && p[0] == 123);
#endif
  assert(!mir2llvm_remap_pages(p, page, 0) && p[0] == 123);
  p = mir2llvm_remap_pages(p, page, page * 2);
  assert(p && p[0] == 123);
  p[page] = 5;
#ifdef __APPLE__
  assert(mir2llvm_remap_pages(p, page * 2, page) == p && p[0] == 123);
  mir2llvm_unmap_pages(p, page);
#else
  mir2llvm_unmap_pages(p, page * 2);
#endif
  assert(!pthread_mutex_init(&done.mutex, NULL));
  assert(!pthread_cond_init(&done.condition, NULL));
  assert(!mir2llvm_spawn(&done, NULL, SIZE_MAX));
  assert(mir2llvm_spawn(&done, NULL, 0));
  assert(mir2llvm_spawn(&done, &done, requested));
  assert(!pthread_mutex_lock(&done.mutex));
  while (done.complete != 2) assert(!pthread_cond_wait(&done.condition, &done.mutex));
  assert(!pthread_mutex_unlock(&done.mutex));
  assert(!pthread_cond_destroy(&done.condition));
  assert(!pthread_mutex_destroy(&done.mutex));
  return 0;
}
