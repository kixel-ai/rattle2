// Stand in for the three wrappers emitted by hosted.rs. Unlike std::thread's worker,
// this leaves its thread locals entirely to the runtime.
#include "hosted.c"
#include <assert.h>
#include <stdio.h>
#include <sys/uio.h>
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
  assert(!pipe(pipe_fds));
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
  assert(mir2llvm_sys_getdents64(dir, record, 1) == -EINVAL);
  assert(mir2llvm_sys_getdents64(dir, record, 25) == 24);
  long resume = word(record + 8);
  assert(resume != 0 && mir2llvm_sys_getdents64(dir, record, 25) == 24);
  char second[5];
  memcpy(second, record + 19, sizeof second);
  assert(mir2llvm_sys_lseek(dir, resume, SEEK_SET) == resume);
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

static void poll_checks(void) {
  int ends[2];
  assert(!pipe(ends));
  struct pollfd entry = {ends[0], POLLIN, 0};
  assert(!mir2llvm_sys_poll(&entry, 1, 0) && !entry.revents);
  assert(!close(ends[1]));
  assert(mir2llvm_sys_poll(&entry, 1, (unsigned)-1) == 1 && entry.revents);
  assert(!close(ends[0]));
}

#ifdef __linux__
#define SHELL "/bin/sh"

static int next_descriptor(void) {
  int fd = fcntl(2, F_DUPFD, 0);
  assert(fd != -1 && !close(fd));
  return fd;
}

// Runs a shell with these strings, and checks what it writes to its output and its error stream.
static long run_shell(const char *strings, size_t size, unsigned arguments, const char *written) {
  int ends[2];
  assert(!mir2llvm_sys_pipe2(ends, O_CLOEXEC));
  long child = mir2llvm_sys_spawn_child(SHELL, strings, size, arguments, 0, ends[1], ends[1], sizeof SHELL);
  assert(child >= 0 && fcntl(child, F_GETFD) & FD_CLOEXEC);
  assert(!close(ends[1]));
  char text[256];
  size_t length = 0;
  for (long count; (count = read(ends[0], text + length, sizeof text - length));) {
    assert(count > 0);
    length += count;
  }
  if (length != strlen(written) || memcmp(text, written, length)) {
    fprintf(stderr, "a child wrote: %.*s\n", (int)length, text);
    abort();
  }
  assert(!close(ends[0]));
  long status = mir2llvm_sys_wait_child(child, 0);
  assert(mir2llvm_sys_wait_child(child, 0) == -ECHILD);
  assert(mir2llvm_sys_kill_child(child) == -ECHILD);
  assert(!close(child));
  return status;
}

static void child_checks(void) {
  int first = next_descriptor();
  static const char echo[] = "sh\0-c\0echo \"$0 $1 $A\"; echo two >&2; exit 3\0x y\0z\0A=b=c";
  assert(run_shell(echo, sizeof echo, 5, "x y z b=c\ntwo\n") == 3 << 8);
  // A child has no descriptor but its three, an empty mask and no ignored SIGPIPE (bit 12). It uses only what every shell has built in.
  static const char state[] = "sh\0-c\0"
                              "for fd in 3 4 5 6 7 8 9; do [ ! -e /proc/$$/fd/$fd ] || echo has $fd; done;"
                              "while read -r name value; do case $name in SigBlk:) echo $value;; "
                              "SigIgn:) echo $((0x$value & 0x1000));; esac;"
                              "done 0</proc/$$/status";
  signal(SIGPIPE, SIG_IGN);
  assert(run_shell(state, sizeof state, 3, "0000000000000000\n0\n") == 0);
  signal(SIGPIPE, SIG_DFL);
  // Swapped streams: what the child writes as 2 goes to this program's 1.
  int ends[2];
  assert(!mir2llvm_sys_pipe2(ends, O_CLOEXEC));
  int kept = dup(1);
  assert(dup2(ends[1], 1) == 1);
  static const char swapped[] = "sh\0-c\0echo swapped >&2";
  long child = mir2llvm_sys_spawn_child(SHELL, swapped, sizeof swapped, 3, 0, 2, 1, sizeof SHELL);
  assert(dup2(kept, 1) == 1 && !close(kept) && !close(ends[1]));
  char text[16];
  assert(child >= 0 && read(ends[0], text, sizeof text) == 8 && !memcmp(text, "swapped\n", 8));
  assert(!close(ends[0]) && !mir2llvm_sys_wait_child(child, 0) && !close(child));

  static const char waits[] = "sh\0-c\0read line";
  assert(!mir2llvm_sys_pipe2(ends, O_CLOEXEC));
  child = mir2llvm_sys_spawn_child(SHELL, waits, sizeof waits, 3, ends[0], 1, 2, sizeof SHELL);
  assert(child >= 0 && mir2llvm_sys_wait_child(child, 1) == -EAGAIN);
  assert(!mir2llvm_sys_kill_child(child) && mir2llvm_sys_wait_child(child, 0) == SIGKILL);
  assert(!close(child) && !close(ends[0]) && !close(ends[1]));

  // This very process, and what is no process at all.
  long own = syscall(SYS_pidfd_open, getpid(), 0);
  assert(own >= 0 && mir2llvm_sys_kill_child(own) == -ECHILD && !close(own));
  assert(mir2llvm_sys_kill_child(0) < 0 && mir2llvm_sys_kill_child(1000000) == -EBADF);
  assert(mir2llvm_sys_wait_child(1, 2) == -EINVAL);

  // Each failure leaves neither a process nor a descriptor.
  assert(mir2llvm_sys_spawn_child("/no/such", echo, sizeof echo, 5, 0, 1, 2, 9) == -ENOENT);
  assert(mir2llvm_sys_spawn_child("/", echo, sizeof echo, 5, 0, 1, 2, 2) == -EACCES);
  assert(mir2llvm_sys_spawn_child(SHELL, echo, sizeof echo, 5, 0, 1000000, 2, sizeof SHELL) == -EBADF);
  assert(mir2llvm_sys_spawn_child(SHELL, echo, sizeof echo - 1, 5, 0, 1, 2, sizeof SHELL) == -EINVAL);
  assert(mir2llvm_sys_spawn_child(SHELL, echo, sizeof echo, 7, 0, 1, 2, sizeof SHELL) == -EINVAL);
  assert(waitpid(-1, NULL, WNOHANG) == -1 && errno == ECHILD);
  assert(next_descriptor() == first);
}
#endif

int mir2llvm_main(void) {
  const void *const *b = mir2llvm_inputs;
  const char *const *argv = b[3];
  const char *const *env = b[4];
  assert(!strcmp(argv[1], "two words"));
  assert(!argv[2] && b[0] == argv[0] && b[1] == argv[1] + strlen(argv[1]) + 1);
  assert(env == argv + 3 && b[1] == env[0] && !strcmp(env[0], "HOSTED=a=b"));
  assert(!env[1] && b[5] == env + 2 && b[2] == env[0] + strlen(env[0]) + 1);
  metadata();
  io_checks();
  directory_checks();
  rename_checks();
  poll_checks();
#ifdef __linux__
  child_checks();
#endif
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
