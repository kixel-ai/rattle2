// Linux and Apple Silicon process support. Link this object beside runtime.c only for hosted translations.
// Rattle's proofs end at MIR. Both the translation and this ABI boundary are tested.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <poll.h>
#include <pthread.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

#ifdef __APPLE__
#include <dirent.h>
#include <stdio.h>
#include <sys/sysctl.h>
#include <sys/uio.h>
#include <time.h>

// Linux x86-64 errno numbers. Darwin shares 1..34 except EDEADLK. Do not expose
// a Darwin-only error as an unrelated Linux error.
static int linux_errno(int error) {
  if (error == EAGAIN) return 11;
  if (error == EDEADLK) return 35;
  if (error >= EPERM && error <= ERANGE) return error;
  switch (error) {
    case EINPROGRESS: return 115;
    case EALREADY: return 114;
    case ENOTSOCK: return 88;
    case EDESTADDRREQ: return 89;
    case EMSGSIZE: return 90;
    case EPROTOTYPE: return 91;
    case ENOPROTOOPT: return 92;
    case EPROTONOSUPPORT: return 93;
    case ESOCKTNOSUPPORT: return 94;
    case ENOTSUP: case EOPNOTSUPP: return 95;
    case EPFNOSUPPORT: return 96;
    case EAFNOSUPPORT: return 97;
    case EADDRINUSE: return 98;
    case EADDRNOTAVAIL: return 99;
    case ENETDOWN: return 100;
    case ENETUNREACH: return 101;
    case ENETRESET: return 102;
    case ECONNABORTED: return 103;
    case ECONNRESET: return 104;
    case ENOBUFS: return 105;
    case EISCONN: return 106;
    case ENOTCONN: return 107;
    case ESHUTDOWN: return 108;
    case ETOOMANYREFS: return 109;
    case ETIMEDOUT: return 110;
    case ECONNREFUSED: return 111;
    case ELOOP: return 40;
    case ENAMETOOLONG: return 36;
    case EHOSTDOWN: return 112;
    case EHOSTUNREACH: return 113;
    case ENOTEMPTY: return 39;
    case EPROCLIM: return 11;
    case EUSERS: return 87;
    case EDQUOT: return 122;
    case ESTALE: return 116;
    case EREMOTE: return 66;
    case ENOLCK: return 37;
    case ENOSYS: return 38;
    case EFTYPE: return 22;
    case EAUTH: case ENEEDAUTH: case ENOPOLICY: return 13;
    case EOVERFLOW: return 75;
    case EBADEXEC: case EBADARCH: case ESHLIBVERS: case EBADMACHO: return 8;
    case ECANCELED: return 125;
    case EIDRM: return 43;
    case ENOMSG: return 42;
    case EILSEQ: return 84;
    case ENOATTR: case ENODATA: return 61;
    case EBADMSG: return 74;
    case EMULTIHOP: return 72;
    case ENOLINK: return 67;
    case ENOSR: return 63;
    case ENOSTR: return 60;
    case EPROTO: return 71;
    case ETIME: return 62;
    case ENOTRECOVERABLE: return 131;
    case EOWNERDEAD: return 130;
    case EQFULL: return 105;
    default: return EIO;
  }
}

static long result(long value) { return value == -1 ? -linux_errno(errno) : value; }

// Only Linux's -100 selects the working directory. A Linux -2 is an invalid fd.
static int directory(unsigned fd) {
  if (fd == (unsigned)-100) return AT_FDCWD;
  return fd > INT_MAX ? -1 : (int)fd;
}

static int open_flags(unsigned flags) {
  // Linux x86-64 access mode, create, exclusive, no controlling terminal,
  // truncate, append, nonblocking, data sync, direct, large file, directory,
  // no follow, close on exec and sync. Reject unknown flags before any effects.
  const unsigned known = 3 | 0100 | 0200 | 0400 | 01000 | 02000 | 04000 | 010000 |
                         040000 | 0100000 | 0200000 | 0400000 | 02000000 | 04010000;
  if ((flags & ~known) || (flags & 3) == 3) return -1;
  int host = flags & 3;
  if (flags & 0100) host |= O_CREAT;
  if (flags & 0200) host |= O_EXCL;
  if (flags & 0400) host |= O_NOCTTY;
  if (flags & 01000) host |= O_TRUNC;
  if (flags & 02000) host |= O_APPEND;
  if (flags & 04000) host |= O_NONBLOCK;
  if (flags & 04010000) host |= O_SYNC;
  if (flags & 0200000) host |= O_DIRECTORY;
  if (flags & 0400000) host |= O_NOFOLLOW;
  if (flags & 02000000) host |= O_CLOEXEC;
  return host;
}

long mir2llvm_sys_openat(unsigned dir, const char *path, unsigned flags, unsigned mode, size_t path_size) {
  (void)path_size;
  int host = open_flags(flags);
  if (host == -1) return -EINVAL;
  int fd = openat(directory(dir), path, host, mode);
  if (fd == -1) return result(-1);
  // Linux O_LARGEFILE is redundant. O_DIRECT requests uncached IO where supported.
  if (flags & 040000) (void)fcntl(fd, F_NOCACHE, 1);
  return fd;
}

long mir2llvm_sys_unlinkat(unsigned dir, const char *path, unsigned flags, size_t path_size) {
  (void)path_size;
  if (flags & ~0x200u) return -EINVAL;
  if (unlinkat(directory(dir), path, flags ? AT_REMOVEDIR : 0) == 0) return 0;
  int error = errno;
  // Darwin reports EPERM when unlinkat is asked to remove a directory without
  // AT_REMOVEDIR. Linux exposes that case as EISDIR.
  if (!flags && error == EPERM) {
    struct stat status;
    if (fstatat(directory(dir), path, &status, AT_SYMLINK_NOFOLLOW) == 0 && S_ISDIR(status.st_mode)) {
      error = EISDIR;
    }
  }
  return -linux_errno(error);
}

long mir2llvm_sys_renameat2(unsigned old_dir, const char *old_path, unsigned new_dir, const char *new_path,
                           unsigned flags, size_t old_size, size_t new_size) {
  (void)old_size, (void)new_size;
  int from = directory(old_dir), to = directory(new_dir);
  if (!flags) return result(renameat(from, old_path, to, new_path));
  if (flags != 1 && flags != 2) return -EINVAL;
  return result(renameatx_np(from, old_path, to, new_path, flags == 1 ? RENAME_EXCL : RENAME_SWAP));
}

// A DIR owns the fd until closedir. readdir's result stays valid until the next read on
// that stream. Keep one entry pending when the caller ran out of room, even on EINVAL.
struct stream {
  int fd;
  DIR *dir;
  struct dirent *pending;
  struct stream *next;
};
static struct stream *streams;
static pthread_mutex_t stream_lock = PTHREAD_MUTEX_INITIALIZER;

static struct stream **find_stream(int fd) {
  struct stream **link = &streams;
  while (*link && (*link)->fd != fd) link = &(*link)->next;
  return link;
}

static long read_directory(int fd, unsigned char *buffer, unsigned size) {
  struct stream *s = *find_stream(fd);
  if (!s) {
    s = calloc(1, sizeof *s);
    if (!s) return -ENOMEM;
    s->dir = fdopendir(fd);
    if (!s->dir) {
      long error = result(-1);
      free(s);
      return error;
    }
    s->fd = fd;
    s->next = streams;
    streams = s;
  }
  unsigned used = 0;
  do {
    if (!s->pending) {
      errno = 0;
      s->pending = readdir(s->dir);
      if (!s->pending) return !used && errno ? result(-1) : (long)used;
    }
    const struct dirent *entry = s->pending;
    // Linux linux_dirent64 has a 19-byte header and pads the whole record to 8 bytes.
    uint16_t length = (19 + entry->d_namlen + 1 + 7) & ~7;
    if (length > size - used) return used ? (long)used : -EINVAL;
    // Darwin can return cookie zero *after* an entry. Reserve offset zero for rewind.
    long cookie = telldir(s->dir);
    if (cookie == -1) return used ? (long)used : result(-1);
    if (cookie == LONG_MAX) return used ? (long)used : -linux_errno(EOVERFLOW);
    long next = cookie + 1;
    unsigned char *record = buffer + used;
    memcpy(record, &entry->d_ino, 8);
    memcpy(record + 8, &next, 8);
    memcpy(record + 16, &length, 2);
    record[18] = entry->d_type;
    memcpy(record + 19, entry->d_name, entry->d_namlen);
    memset(record + 19 + entry->d_namlen, 0, length - 19 - entry->d_namlen);
    used += length;
    s->pending = NULL;
  } while (used < size);
  return used;
}

long mir2llvm_sys_getdents64(unsigned fd, void *buffer, unsigned size) {
  pthread_mutex_lock(&stream_lock);
  long count = read_directory(fd, buffer, size);
  pthread_mutex_unlock(&stream_lock);
  return count;
}

long mir2llvm_sys_close(unsigned fd) {
  pthread_mutex_lock(&stream_lock);
  struct stream **link = find_stream(fd);
  struct stream *s = *link;
  if (s) *link = s->next;
  long status = result(s ? closedir(s->dir) : close(fd));
  pthread_mutex_unlock(&stream_lock);
  free(s);
  return status;
}

long mir2llvm_sys_lseek(unsigned fd, size_t offset, unsigned origin) {
  pthread_mutex_lock(&stream_lock);
  struct stream *s = *find_stream(fd);
  long position;
  if (!s) {
    unsigned host_origin = origin;
    // Linux uses 3 for SEEK_DATA and 4 for SEEK_HOLE. Darwin reverses them.
    if (origin == 3) host_origin = SEEK_DATA;
    if (origin == 4) host_origin = SEEK_HOLE;
    position = result(lseek(fd, (off_t)offset, host_origin));
  } else if (origin == SEEK_SET && offset <= LONG_MAX) {
    if (!offset) rewinddir(s->dir);
    else seekdir(s->dir, offset - 1);
    s->pending = NULL;
    position = offset;
  } else {
    position = -EINVAL;
  }
  pthread_mutex_unlock(&stream_lock);
  return position;
}

long mir2llvm_sys_fdatasync(unsigned fd) { return result(fsync(fd)); }
long mir2llvm_sys_fsync(unsigned fd) { return result(fsync(fd)); }
long mir2llvm_sys_ftruncate(unsigned fd, size_t size) { return result(ftruncate(fd, size)); }
long mir2llvm_sys_mkdir(const char *path, unsigned mode, size_t path_size) {
  (void)path_size;
  return result(mkdir(path, mode));
}

// Linux x86-64 MAX_RW_COUNT is INT_MAX rounded down to a 4 KiB page.
// Darwin rejects a larger-than-INT_MAX request instead of making a short transfer.
static const size_t max_rw = 0x7ffff000;
static size_t io_size(size_t size) { return size < max_rw ? size : max_rw; }

long mir2llvm_sys_pread64(unsigned fd, void *buffer, size_t size, size_t offset) {
  return result(pread(fd, buffer, io_size(size), offset));
}
long mir2llvm_sys_pwrite64(unsigned fd, const void *buffer, size_t size, size_t offset) {
  return result(pwrite(fd, buffer, io_size(size), offset));
}
long mir2llvm_sys_read(unsigned fd, void *buffer, size_t size) {
  return result(read(fd, buffer, io_size(size)));
}
long mir2llvm_sys_write(unsigned fd, const void *buffer, size_t size) {
  return result(write(fd, buffer, io_size(size)));
}

// Always issue one call. A second read could block on an open pipe and a second
// write could interleave with another writer. For oversized requests transfer a
// prefix of whole vectors, or part of the first nonempty vector if even it exceeds the limit.
static long vector_io(bool writing, unsigned fd, const struct iovec *vectors, size_t count) {
  if (count > IOV_MAX) return -EINVAL;
  // Darwin disallows zero vectors. Linux still checks the descriptor.
  if (!count) return fcntl(fd, F_GETFD) == -1 ? result(-1) : 0;
  size_t left = max_rw;
  for (size_t index = 0; index < count; ++index) {
    if (vectors[index].iov_len > left) {
      if (left == max_rw) {
        void *buffer = vectors[index].iov_base;
        return writing ? mir2llvm_sys_write(fd, buffer, left) : mir2llvm_sys_read(fd, buffer, left);
      }
      count = index;
      break;
    }
    left -= vectors[index].iov_len;
  }
  return result(writing ? writev(fd, vectors, count) : readv(fd, vectors, count));
}
long mir2llvm_sys_readv(unsigned fd, void *buffers, size_t count) {
  return vector_io(false, fd, buffers, count);
}
long mir2llvm_sys_writev(unsigned fd, const void *buffers, size_t count) {
  return vector_io(true, fd, buffers, count);
}
long mir2llvm_sys_report(const void *message, size_t size) { return mir2llvm_sys_write(STDERR_FILENO, message, size); }

long mir2llvm_sys_clock_gettime(unsigned clock, void *time) {
  clockid_t host;
  switch (clock) {
    case 0: host = CLOCK_REALTIME; break;
    case 1: host = CLOCK_MONOTONIC; break;
    case 4: host = CLOCK_MONOTONIC_RAW; break;
    default: return -EINVAL;
  }
  struct timespec now;
  if (clock_gettime(host, &now) == -1) return result(-1);
  memcpy(time, &now, sizeof now);
  return 0;
}

long mir2llvm_sys_nanosleep(const void *time, void *left) {
  struct timespec duration, remaining;
  memcpy(&duration, time, sizeof duration);
  long status = result(nanosleep(&duration, &remaining));
  if (status == -EINTR && left) memcpy(left, &remaining, sizeof remaining);
  return status;
}

long mir2llvm_sys_sched_getaffinity(unsigned pid, unsigned size, void *mask) {
  if (pid && pid != (unsigned)getpid()) return -ESRCH;
  int cpus;
  size_t length = sizeof cpus;
  if (sysctlbyname("hw.logicalcpu", &cpus, &length, NULL, 0) || cpus <= 0) {
    cpus = sysconf(_SC_NPROCESSORS_ONLN);
    if (cpus <= 0) return -EIO;
  }
  // Linux copies out whole machine words.
  size_t bytes = ((size_t)cpus + 63) / 64 * 8;
  if (size < bytes || size % 8) return -EINVAL;
  memset(mask, 0, bytes);
  memset(mask, 0xff, cpus / 8);
  if (cpus % 8) ((unsigned char *)mask)[cpus / 8] = (1u << (cpus % 8)) - 1;
  return bytes;
}

// Rattle reconstructs Linux dev_t from the two statx fields. Match that encoding in stat.
static uint64_t device(dev_t dev) {
  uint64_t low = minor(dev);
  return ((uint64_t)major(dev) << 8) | (low & 255) | ((low >> 8) << 20);
}

static int status_at(unsigned dir, const char *path, struct stat *s, unsigned flags) {
  if (flags & ~(0x100u | 0x1000u)) {
    errno = EINVAL;
    return -1;
  }
  if (!path) {
    errno = EFAULT;
    return -1;
  }
  int fd = directory(dir);
  if ((flags & 0x1000) && !*path) return fd == AT_FDCWD ? stat(".", s) : fstat(fd, s);
  return fstatat(fd, path, s, flags & 0x100 ? AT_SYMLINK_NOFOLLOW : 0);
}

struct statx_time {
  int64_t seconds;
  uint32_t nanos, reserved;
};
struct linux_statx {
  uint32_t mask, blksize;
  uint64_t attributes;
  uint32_t nlink, uid, gid;
  uint16_t mode, pad;
  uint64_t ino, size, blocks, attributes_mask;
  struct statx_time accessed, created, changed, modified;
  uint32_t rdev_major, rdev_minor, dev_major, dev_minor;
  uint64_t reserved[14];
};
_Static_assert(sizeof(struct linux_statx) == 256, "");

static struct statx_time timestamp(struct timespec t) {
  return (struct statx_time){t.tv_sec, (uint32_t)t.tv_nsec, 0};
}

long mir2llvm_sys_statx(unsigned dir, const char *path, unsigned flags, unsigned mask, void *out, size_t path_size) {
  (void)path_size;
  if (mask & 0x80000000u) return -EINVAL; // STATX__RESERVED
  struct stat s;
  if (status_at(dir, path, &s, flags) == -1) return result(-1);
  struct linux_statx packed = {
      .mask = 0xfff, // STATX_BASIC_STATS | STATX_BTIME
      .blksize = s.st_blksize, .nlink = s.st_nlink, .uid = s.st_uid, .gid = s.st_gid,
      .mode = s.st_mode, .ino = s.st_ino, .size = s.st_size, .blocks = s.st_blocks,
      .accessed = timestamp(s.st_atimespec), .created = timestamp(s.st_birthtimespec),
      .changed = timestamp(s.st_ctimespec), .modified = timestamp(s.st_mtimespec),
      .rdev_major = major(s.st_rdev), .rdev_minor = minor(s.st_rdev),
      .dev_major = major(s.st_dev), .dev_minor = minor(s.st_dev),
  };
  memcpy(out, &packed, sizeof packed);
  return 0;
}

#else
#include <signal.h>
#include <sys/syscall.h>
#include <sys/wait.h>

// Rattle expects the kernel result, including the byte count of sched_getaffinity and negative errno on failure.
// Trailing path lengths describe the memory read by the call. Linux takes the NUL-terminated path alone.
static long result(long value) { return value == -1 ? -errno : value; }

long mir2llvm_sys_clock_gettime(unsigned clock, void *time) {
  return result(syscall(SYS_clock_gettime, clock, time));
}
long mir2llvm_sys_close(unsigned fd) { return result(syscall(SYS_close, fd)); }
long mir2llvm_sys_fdatasync(unsigned fd) { return result(syscall(SYS_fdatasync, fd)); }
long mir2llvm_sys_fsync(unsigned fd) { return result(syscall(SYS_fsync, fd)); }
long mir2llvm_sys_ftruncate(unsigned fd, size_t size) {
  return result(syscall(SYS_ftruncate, fd, size));
}
long mir2llvm_sys_getdents64(unsigned fd, void *buffer, unsigned size) {
  return result(syscall(SYS_getdents64, fd, buffer, size));
}
long mir2llvm_sys_lseek(unsigned fd, size_t offset, unsigned origin) {
  return result(syscall(SYS_lseek, fd, offset, origin));
}
long mir2llvm_sys_mkdir(const char *path, unsigned mode, size_t path_size) {
  (void)path_size;
  return result(syscall(SYS_mkdirat, AT_FDCWD, path, mode));
}
long mir2llvm_sys_nanosleep(const void *time, void *left) {
  return result(syscall(SYS_nanosleep, time, left));
}
long mir2llvm_sys_pipe2(void *fds, unsigned flags) {
  // Rattle uses x86-64 O_DIRECT. Reject unknown bits before translating it,
  // since the ARM64 value would be an invalid flag on x86-64. O_EXCL is O_NOTIFICATION_PIPE.
  if (flags & ~(O_CLOEXEC | O_NONBLOCK | O_EXCL | 0040000u)) return -EINVAL;
  if (flags & 0040000u) flags = (flags & ~0040000u) | O_DIRECT;
  return result(syscall(SYS_pipe2, fds, flags));
}
long mir2llvm_sys_pread64(unsigned fd, void *buffer, size_t size, size_t offset) {
  return result(syscall(SYS_pread64, fd, buffer, size, offset));
}
long mir2llvm_sys_pwrite64(unsigned fd, const void *buffer, size_t size, size_t offset) {
  return result(syscall(SYS_pwrite64, fd, buffer, size, offset));
}
long mir2llvm_sys_read(unsigned fd, void *buffer, size_t size) {
  return result(syscall(SYS_read, fd, buffer, size));
}
long mir2llvm_sys_readv(unsigned fd, void *buffers, size_t count) {
  return result(syscall(SYS_readv, fd, buffers, count));
}
long mir2llvm_sys_renameat2(unsigned old_dir, const char *old_path, unsigned new_dir, const char *new_path,
                          unsigned flags, size_t old_size, size_t new_size) {
  (void)old_size, (void)new_size;
  return result(syscall(SYS_renameat2, old_dir, old_path, new_dir, new_path, flags));
}
long mir2llvm_sys_report(const void *message, size_t size) {
  return result(syscall(SYS_write, STDERR_FILENO, message, size));
}
long mir2llvm_sys_sched_getaffinity(unsigned pid, unsigned size, void *mask) {
  return result(syscall(SYS_sched_getaffinity, pid, size, mask));
}
// statx has the same layout on both targets.
long mir2llvm_sys_statx(unsigned dir, const char *path, unsigned flags, unsigned mask, void *out, size_t path_size) {
  (void)path_size;
  return result(syscall(SYS_statx, dir, path, flags, mask, out));
}
long mir2llvm_sys_unlinkat(unsigned dir, const char *path, unsigned flags, size_t path_size) {
  (void)path_size;
  return result(syscall(SYS_unlinkat, dir, path, flags));
}
long mir2llvm_sys_write(unsigned fd, const void *buffer, size_t size) {
  return result(syscall(SYS_write, fd, buffer, size));
}
long mir2llvm_sys_writev(unsigned fd, const void *buffers, size_t count) {
  return result(syscall(SYS_writev, fd, buffers, count));
}

// The pinned library uses x86-64 flag numbers. Clear all four before inserting any host bits as they overlap.
// O_LARGEFILE has no effect on a 64-bit Linux process and libc may define it as zero.
static unsigned open_flags(unsigned flags) {
  unsigned host = flags & ~(0040000u | 0100000u | 0200000u | 0400000u);
  if (flags & 0040000) host |= O_DIRECT;
  if (flags & 0100000) host |= O_LARGEFILE;
  if (flags & 0200000) host |= O_DIRECTORY;
  if (flags & 0400000) host |= O_NOFOLLOW;
  return host;
}

long mir2llvm_sys_openat(unsigned dir, const char *path, unsigned flags, unsigned mode, size_t path_size) {
  (void)path_size;
  return result(syscall(SYS_openat, dir, path, open_flags(flags), mode));
}

static uint64_t device(dev_t dev) { return dev; }
static int status_at(unsigned dir, const char *path, struct stat *s, unsigned flags) {
  return fstatat(dir, path, s, flags);
}

// A child process, for Rattle's `calls_with_children` table. No proof covers this: the table states what each call has to do.

// Gives the child its three streams. A source below 3 is first moved out of the way of the others.
static int take_streams(int streams[3]) {
  for (int index = 0; index != 3; ++index) {
    if (streams[index] == index || streams[index] > 2) continue;
    streams[index] = fcntl(streams[index], F_DUPFD_CLOEXEC, 3);
    if (streams[index] == -1) return errno;
  }
  for (int index = 0; index != 3; ++index) {
    if (streams[index] != index) {
      if (dup2(streams[index], index) == -1) return errno;
      continue;
    }
    // The parent's own stream may be closed, and then so is the child's.
    int flags = fcntl(index, F_GETFD);
    if (flags != -1 && fcntl(index, F_SETFD, flags & ~FD_CLOEXEC) == -1) return errno;
  }
  return 0;
}

// Runs in the child, whose memory is a copy, so it may only make calls that are safe after a fork.
static _Noreturn void become(const char *program, char **arguments, char **variables, int streams[3], int report) {
  int error = take_streams(streams);
  // The mask stays blocked until each handler is gone.
  if (!error && signal(SIGPIPE, SIG_DFL) == SIG_ERR) error = errno;
  sigset_t none;
  sigemptyset(&none);
  if (!error && sigprocmask(SIG_SETMASK, &none, NULL) == -1) error = errno;
  if (!error) {
    execve(program, arguments, variables);
    error = errno;
  }
  (void)!write(report, &error, sizeof error);
  _exit(127);
}

// The strings end at their zeros. Those after the first `argument_count` are the environment.
static char **list_strings(char *strings, size_t size, unsigned argument_count, char ***variables) {
  size_t count = 0;
  if (size && strings[size - 1]) return errno = EINVAL, NULL;
  for (size_t index = 0; index != size; ++index) count += !strings[index];
  if (argument_count > count) return errno = EINVAL, NULL;
  char **list = calloc(count + 2, sizeof *list);
  if (!list) return NULL;
  size_t next = 0;
  for (size_t index = 0; index != count; ++index) {
    list[next++] = strings;
    strings += strlen(strings) + 1;
    if (index + 1 == argument_count) ++next;
  }
  *variables = list + argument_count + 1;
  // With no arguments, the list's first null comes before the variables.
  if (!argument_count) {
    memmove(list + 1, list, count * sizeof *list);
    list[0] = NULL;
  }
  return list;
}

static long start_child(const char *program, char **arguments, char **variables, int streams[3]) {
  int report[2], child = -1, error = 0;
  if (pipe2(report, O_CLOEXEC) == -1) return -errno;
  // The child writes to it after it has replaced its streams.
  if (report[1] < 3) {
    int moved = fcntl(report[1], F_DUPFD_CLOEXEC, 3);
    if (moved == -1) error = errno;
    close(report[1]);
    report[1] = moved;
    if (error) return close(report[0]), -error;
  }
  sigset_t all, before;
  sigfillset(&all);
  pthread_sigmask(SIG_SETMASK, &all, &before);
  // CLONE_PIDFD marks the descriptor to close on execve. The last two arguments differ in order between targets.
  long process = syscall(SYS_clone, 0x1000 | SIGCHLD, NULL, &child, NULL, NULL);
  if (!process) become(program, arguments, variables, streams, report[1]);
  if (process == -1) error = errno;
  pthread_sigmask(SIG_SETMASK, &before, NULL);
  close(report[1]);
  if (process != -1) {
    ssize_t count;
    do count = read(report[0], &error, sizeof error);
    while (count == -1 && errno == EINTR);
    if (count != sizeof error) error = 0;
    if (error) {
      while (waitpid(process, NULL, 0) == -1 && errno == EINTR) {}
      close(child);
    }
  }
  close(report[0]);
  return error ? -error : child;
}

long mir2llvm_sys_spawn_child(const char *program, const void *strings, size_t size, unsigned argument_count,
                              unsigned input, unsigned output, unsigned errors, size_t program_size) {
  (void)program_size;
  if (input > INT_MAX || output > INT_MAX || errors > INT_MAX) return -EBADF;
  int streams[3] = {(int)input, (int)output, (int)errors};
  char **variables;
  char **arguments = list_strings((char *)strings, size, argument_count, &variables);
  if (!arguments) return -errno;
  long child = start_child(program, arguments, variables, streams);
  free(arguments);
  return child;
}

enum { OF_DESCRIPTOR = 3 }; // P_PIDFD, which an older libc lacks

long mir2llvm_sys_wait_child(unsigned process, unsigned is_polled) {
  if (is_polled > 1) return -EINVAL;
  siginfo_t info = {0};
  if (waitid(OF_DESCRIPTOR, process, &info, WEXITED | (is_polled ? WNOHANG : 0)) == -1) return -errno;
  if (!info.si_pid) return -EAGAIN;
  // As wait4 packs it.
  if (info.si_code == CLD_EXITED) return (info.si_status & 0xff) << 8;
  return info.si_status | (info.si_code == CLD_DUMPED ? 0x80 : 0);
}

long mir2llvm_sys_kill_child(unsigned process) {
  // Rattle's theorem assumes that a program sends itself no signal. No process is its own child, so this refuses it.
  siginfo_t info = {0};
  if (waitid(OF_DESCRIPTOR, process, &info, WEXITED | WNOHANG | WNOWAIT) == -1) return -errno;
  return result(syscall(SYS_pidfd_send_signal, process, SIGKILL, NULL, 0));
}
#endif

long mir2llvm_sys_poll(void *entries, unsigned count, unsigned timeout) {
  return result(poll(entries, count, (int)timeout));
}

// struct stat as read by Rattle, including padding. Its buffer can have byte alignment.
struct x86_stat {
  uint64_t dev, ino, nlink;
  uint32_t mode, uid, gid, pad;
  uint64_t rdev;
  int64_t size, blksize, blocks;
  int64_t atime, atime_nsec, mtime, mtime_nsec, ctime, ctime_nsec;
  int64_t reserved[3];
};
_Static_assert(sizeof(struct x86_stat) == 144, "");

static long pack_stat(void *out, const struct stat *s) {
#ifdef __APPLE__
  struct timespec a = s->st_atimespec, m = s->st_mtimespec, c = s->st_ctimespec;
#else
  struct timespec a = s->st_atim, m = s->st_mtim, c = s->st_ctim;
#endif
  struct x86_stat packed = {
      .dev = device(s->st_dev), .ino = s->st_ino, .nlink = s->st_nlink,
      .mode = s->st_mode, .uid = s->st_uid, .gid = s->st_gid, .rdev = device(s->st_rdev),
      .size = s->st_size, .blksize = s->st_blksize, .blocks = s->st_blocks,
      .atime = a.tv_sec, .atime_nsec = a.tv_nsec,
      .mtime = m.tv_sec, .mtime_nsec = m.tv_nsec,
      .ctime = c.tv_sec, .ctime_nsec = c.tv_nsec,
  };
  memcpy(out, &packed, sizeof packed);
  return 0;
}

long mir2llvm_sys_fstat(unsigned fd, void *out) {
  struct stat s;
  return fstat(fd, &s) == -1 ? result(-1) : pack_stat(out, &s);
}
long mir2llvm_sys_lstat(const char *path, void *out, size_t path_size) {
  (void)path_size;
  struct stat s;
  return lstat(path, &s) == -1 ? result(-1) : pack_stat(out, &s);
}
long mir2llvm_sys_newfstatat(unsigned dir, const char *path, void *out, unsigned flags, size_t path_size) {
  (void)path_size;
  struct stat s;
  return status_at(dir, path, &s, flags) == -1 ? result(-1) : pack_stat(out, &s);
}

void *mir2llvm_map_pages(size_t size) {
  if (!size) return NULL;
  void *memory = mmap(NULL, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
  return memory == MAP_FAILED ? NULL : memory;
}
void mir2llvm_unmap_pages(void *start, size_t size) {
  if (size && munmap(start, size) != 0) abort();
}
void *mir2llvm_remap_pages(void *start, size_t size, size_t new_size) {
#ifdef __APPLE__
  if (!start || !size || !new_size || new_size > PTRDIFF_MAX) return NULL;
  if (new_size == size) return start;
  if (new_size < size) {
    // Retain the partial page, release whole trailing pages so a later unmap of new_size suffices.
    long page = sysconf(_SC_PAGESIZE);
    if (page <= 0) return NULL;
    size_t keep = (new_size + page - 1) / page * page;
    if (keep < size && munmap((char *)start + keep, size - keep)) return NULL;
    return start;
  }
  void *memory = mir2llvm_map_pages(new_size);
  if (!memory) return NULL;
  memcpy(memory, start, size);
  if (munmap(start, size)) {
    mir2llvm_unmap_pages(memory, new_size);
    return NULL;
  }
  return memory;
#else
  // Rattle only grows a mapping. A null result must leave the old mapping intact.
  if (!size || !new_size || new_size < size) return NULL;
  void *memory = mremap(start, size, new_size, MREMAP_MAYMOVE);
  return memory == MAP_FAILED ? NULL : memory;
#endif
}

// C entry points emitted by hosted.rs. A Rattle function pointer uses LLVM fastcc.
extern int mir2llvm_main(void);
extern void mir2llvm_run(void *entry, void *argument);
extern void mir2llvm_destroy_locals(void);

static pthread_key_t exit_key;

static void destroy(void *value) {
  (void)value;
  // pthreads has already cleared the key. Rattle's joinable threads may have drained the list before notifying join.
  mir2llvm_destroy_locals();
}

struct job {
  void *entry;
  void *argument;
};

static void *run(void *opaque) {
  struct job job = *(struct job *)opaque;
  free(opaque);
  if (pthread_setspecific(exit_key, &exit_key) != 0) abort();
  mir2llvm_run(job.entry, job.argument);
#ifdef __APPLE__
  // Darwin can discard Mach-O thread locals before pthread key destructors run.
  // Drain while they are live and disarm the key for this thread.
  if (pthread_setspecific(exit_key, NULL) != 0) abort();
  mir2llvm_destroy_locals();
#endif
  return NULL;
}

static bool set_stack(pthread_attr_t *attr, size_t bytes) {
#ifdef __APPLE__
  // Use the macOS main thread's 8 MiB stack budget for recursive compiler work.
  // Apple's Threading Programming Guide lists only 512 KiB for secondary threads.
  if (!bytes) bytes = 8 * 1024 * 1024;
#else
  if (!bytes) return true;
#endif
  long page = sysconf(_SC_PAGESIZE);
  long minimum = PTHREAD_STACK_MIN;
  if (page <= 0 || minimum <= 0) return false;
  if (bytes < (size_t)minimum) bytes = minimum;
  if (bytes > SIZE_MAX - (page - 1)) return false;
  return pthread_attr_setstacksize(attr, (bytes + page - 1) / page * page) == 0;
}

bool mir2llvm_spawn(void *entry, void *argument, size_t stack_size) {
  pthread_attr_t attr;
  if (pthread_attr_init(&attr) != 0) return false;
  bool started = false;
  if (pthread_attr_setdetachstate(&attr, PTHREAD_CREATE_DETACHED) == 0 && set_stack(&attr, stack_size)) {
    struct job *job = malloc(sizeof *job);
    if (job) {
      *job = (struct job){entry, argument};
      pthread_t thread;
      started = pthread_create(&thread, &attr, run, job) == 0;
      if (!started) free(job);
    }
  }
  pthread_attr_destroy(&attr);
  return started;
}

// std::env expects two contiguous lists of strings and two contiguous, null-terminated pointer arrays. The loader or
// a constructor may already have changed the environment, so snapshot both lists and the bounds in one read-only mapping.
const void *const *mir2llvm_inputs;

static void inputs(size_t argc, char **argv, char **envp) {
  size_t envc = 0;
  while (envp[envc]) ++envc;
  // Six bounds, two lists and terminators. Both counts fit in an int from the loader.
  if (argc > INT_MAX || envc > INT_MAX || argv[argc]) abort();
  size_t size = (6 + argc + 1 + envc + 1) * sizeof(void *);
  char **lists[] = {argv, envp};
  for (size_t i = 0; i < 2; ++i) {
    for (char **s = lists[i]; *s; ++s) {
      if (__builtin_add_overflow(size, strlen(*s) + 1, &size)) abort();
    }
  }
  const void **bounds = mir2llvm_map_pages(size);
  if (!bounds) abort();
  const void **next = bounds + 6;
  char *text = (char *)(next + argc + 1 + envc + 1);
  for (size_t i = 0; i < 2; ++i) {
    bounds[i] = text;
    bounds[3 + i] = next;
    for (char **s = lists[i]; *s; ++s) {
      *next++ = text;
      text = stpcpy(text, *s) + 1;
    }
    *next++ = NULL;
  }
  bounds[2] = text;
  bounds[5] = next;
  if (mprotect(bounds, size, PROT_READ) != 0) abort();
  mir2llvm_inputs = bounds;
}

int main(int argc, char **argv, char **envp) {
  inputs(argc, argv, envp);
  if (pthread_key_create(&exit_key, destroy) != 0 || atexit(mir2llvm_destroy_locals) != 0) abort();
  return mir2llvm_main();
}
