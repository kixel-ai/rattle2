// Starts a process and waits for it, which Rattle's library has no call for.
//
// Neither function keeps a pointer or any state. src/foreign.rt has their contracts, which are axioms.

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <spawn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <dirent.h>
#include <unistd.h>
#ifdef __linux__
#include <sys/prctl.h>
#else
#include <crt_externs.h>
#define environ (*_NSGetEnviron())
#endif

// Where the Rust interpreter worker finds the pipe of the cores.
#define CORES 5

// The environment of a direct proof command. The allocator's settings are those of `Work::command` in snek/src/sandbox.rs, so
// that the compiler runs the same under either runner.
static char *const CLEAN[] = {
	"PATH=/usr/bin:/bin", "HOME=home", "TMPDIR=tmp", "LANG=C.UTF-8", "TERM=dumb",
#ifdef __linux__
	"GLIBC_TUNABLES=glibc.malloc.top_pad=67108864:glibc.malloc.hugetlb=1:glibc.malloc.tcache_count=1000",
#endif
	NULL,
};

// Says that a standard stream of the child is this descriptor, or /dev/null if that is below 0.
static int stream(posix_spawn_file_actions_t *files, int32_t from, int to) {
	return from < 0 ? posix_spawn_file_actions_addopen(files, to, "/dev/null", O_WRONLY, 0)
			: posix_spawn_file_actions_adddup2(files, from, to);
}

// Makes a staged file read-only, unless it is. It may be a hard link into the
// shared cache, whose mode a chmod would change for every run, so another mode
// is an error there.
static int freeze_file(const char *path, const struct stat *status) {
	mode_t want = status->st_mode & 0111 ? 0555 : 0444;
	if ((status->st_mode & 0777) == want) return 0;
	if (status->st_nlink > 1) return EPERM;
	return chmod(path, want) == 0 ? 0 : errno;
}

// Freeze copied inputs while leaving the proof's output and scratch folders
// writable. Symlinked stdlib and checkout trees are deliberately skipped, and
// are made read-only when installed by snek. Top-level proofs stays writable
// because Rattle may create a declared output beside an input, while every
// copied input file itself is read-only.
static int freeze_proof_files(const char *root) {
	DIR *dir = opendir(root);
	if (dir == NULL) return errno;
	struct dirent *entry;
	int error = 0;
	while ((entry = readdir(dir)) != NULL) {
		if (strcmp(entry->d_name, ".") == 0 || strcmp(entry->d_name, "..") == 0) continue;
		char path[4096];
		int size = snprintf(path, sizeof(path), "%s/%s", root, entry->d_name);
		if (size < 0 || (size_t)size >= sizeof(path)) { error = ENAMETOOLONG; break; }
		struct stat status;
		if (lstat(path, &status) != 0) { if (errno == ENOENT) continue; error = errno; break; }
		if (S_ISLNK(status.st_mode)) continue;
		if (S_ISDIR(status.st_mode)) error = freeze_proof_files(path);
		else if (S_ISREG(status.st_mode)) error = freeze_file(path, &status);
		if (error != 0) break;
	}
	closedir(dir);
	return error;
}

static int freeze_inputs_inner(const char *root, int top) {
	DIR *dir = opendir(root);
	if (dir == NULL) return errno;
	struct dirent *entry;
	int error = 0;
	while ((entry = readdir(dir)) != NULL) {
		if (strcmp(entry->d_name, ".") == 0 || strcmp(entry->d_name, "..") == 0) continue;
		if (top && (strcmp(entry->d_name, "tmp") == 0 || strcmp(entry->d_name, "home") == 0 ||
		            strcmp(entry->d_name, "kept") == 0)) continue;
		char path[4096];
		int size = snprintf(path, sizeof(path), "%s/%s", root, entry->d_name);
		if (size < 0 || (size_t)size >= sizeof(path)) { error = ENAMETOOLONG; break; }
		struct stat status;
		if (lstat(path, &status) != 0) { if (errno == ENOENT) continue; error = errno; break; }
		if (S_ISLNK(status.st_mode)) continue;
		if (S_ISDIR(status.st_mode)) {
			if (top && strcmp(entry->d_name, "proofs") == 0) {
				error = freeze_proof_files(path);
				if (error == 0 && chmod(path, (status.st_mode & 0777) | 0700) != 0) error = errno;
			} else {
				error = freeze_inputs_inner(path, 0);
				if (error == 0 && chmod(path, 0555) != 0) error = errno;
			}
		} else if (S_ISREG(status.st_mode)) {
			error = freeze_file(path, &status);
		}
		if (error != 0) break;
	}
	closedir(dir);
	if (error == 0 && chmod(root, 0555) != 0) error = errno;
	return error;
}

static int freeze_inputs(const char *root) {
	/* The root itself is immutable, while top-level proofs remains writable. */
	return freeze_inputs_inner(root, 1);
}

static int thaw_inputs(const char *root) {
	DIR *dir = opendir(root);
	if (dir == NULL) return errno;
	struct dirent *entry;
	int error = 0;
	while ((entry = readdir(dir)) != NULL) {
		if (strcmp(entry->d_name, ".") == 0 || strcmp(entry->d_name, "..") == 0) continue;
		char path[4096];
		int size = snprintf(path, sizeof(path), "%s/%s", root, entry->d_name);
		if (size < 0 || (size_t)size >= sizeof(path)) { error = ENAMETOOLONG; break; }
		struct stat status;
		if (lstat(path, &status) != 0) { if (errno == ENOENT) continue; error = errno; break; }
		if (S_ISLNK(status.st_mode)) continue;
		if (S_ISDIR(status.st_mode)) error = thaw_inputs(path);
		/* Regular files may be hard links into the immutable shared cache. Never
		 * chmod them here, since that would mutate the cache inode. */
		if (error != 0) break;
	}
	closedir(dir);
	if (error == 0 && chmod(root, 0700) != 0) error = errno;
	return error;
}

static int start(char **words, posix_spawn_file_actions_t *files, posix_spawnattr_t *how, int32_t out, int32_t errors,
                 int32_t cores, int input, const char *cwd, pid_t *child) {
	// Rattle's start ignores SIGPIPE, which a child would inherit.
	sigset_t all, none;
	sigfillset(&all);
	sigemptyset(&none);
	int error = posix_spawnattr_setsigdefault(how, &all);
	if (error == 0) error = posix_spawnattr_setsigmask(how, &none);
	// Keep descendants in the runner's process group so interruption reaches
	// Cargo and rustc as well as the immediate worker.
	if (error == 0) error = posix_spawnattr_setpgroup(how, getpgrp());
	short flags = POSIX_SPAWN_SETSIGDEF | POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETPGROUP;
#ifdef __APPLE__
	// Also exclude concurrent pipe and temporary file creation from every child.
	flags |= POSIX_SPAWN_CLOEXEC_DEFAULT;
#endif
	if (error == 0) error = posix_spawnattr_setflags(how, flags);
	if (error == 0) error = input < 0 ? posix_spawn_file_actions_addopen(files, 0, "/dev/null", O_RDONLY, 0)
										 : posix_spawn_file_actions_adddup2(files, input, 0);
	if (error == 0) error = stream(files, out, 1);
	if (error == 0) error = stream(files, errors, 2);
	if (error == 0 && cores >= 0) error = posix_spawn_file_actions_adddup2(files, cores, CORES);
	if (error == 0 && cwd != NULL) error = posix_spawn_file_actions_addchdir_np(files, cwd);
	if (error != 0) return error;
	if (cwd != NULL) return posix_spawn(child, words[0], files, how, words, CLEAN);
	return posix_spawnp(child, words[0], files, how, words, environ);
}

static int32_t spawn(char **words, int32_t out, int32_t errors, int32_t cores, int input, const char *cwd) {
	pid_t child = 0;
	posix_spawn_file_actions_t files;
	int error = posix_spawn_file_actions_init(&files);
	if (error == 0) {
		posix_spawnattr_t how;
		error = posix_spawnattr_init(&how);
		if (error == 0) {
			error = start(words, &files, &how, out, errors, cores, input, cwd, &child);
			posix_spawnattr_destroy(&how);
		}
		posix_spawn_file_actions_destroy(&files);
	}
	return error != 0 ? -error : child;
}

// Darwin has no parent-death signal. Keep the compiler in the group that
// snek supervises and signals on cancellation. Linux can give each proof
// a separate group and tie the leader to this runner with prctl.
static int32_t start_at_direct(char **words, int32_t out, int32_t errors, const char *cwd) {
#ifdef __APPLE__
	return spawn(words, out, errors, -1, -1, cwd);
#else
	pid_t parent = getpid();
	pid_t child = fork();
	if (child < 0) return -errno;
	if (child == 0) {
		if (prctl(PR_SET_PDEATHSIG, SIGKILL) != 0 || getppid() != parent) _exit(127);
		if (setpgid(0, 0) != 0) _exit(127);
		// A compiler that traps leaves no core file.
		struct rlimit cores = {0, 0};
		if (setrlimit(RLIMIT_CORE, &cores) != 0) _exit(127);
		if (chdir(cwd) != 0) _exit(127);
		if (dup2(open("/dev/null", O_RDONLY), STDIN_FILENO) < 0) _exit(127);
		if (out < 0) {
			int fd = open("/dev/null", O_WRONLY);
			if (fd < 0 || dup2(fd, STDOUT_FILENO) < 0) _exit(127);
		} else if (dup2(out, STDOUT_FILENO) < 0) _exit(127);
		if (errors < 0) {
			int fd = open("/dev/null", O_WRONLY);
			if (fd < 0 || dup2(fd, STDERR_FILENO) < 0) _exit(127);
		} else if (dup2(errors, STDERR_FILENO) < 0) _exit(127);
		execvpe(words[0], words, CLEAN);
		_exit(127);
	}
	return child;
#endif
}

// The private worker request is seekable and has no directory entry during use.
static int request_file(void) {
#ifdef __APPLE__
	FILE *file = tmpfile();
	if (file == NULL) return -1;
	int fd = fcntl(fileno(file), F_DUPFD_CLOEXEC, 3);
	int error = errno;
	fclose(file);
	errno = error;
	return fd;
#else
	return memfd_create("snek-step", MFD_CLOEXEC);
#endif
}

// Starts the program that the first word names, looked up in PATH. Each word ends with a NUL. A descriptor below 0 is none, which
// is /dev/null for the output and the errors. Returns the process, or a negative errno.
int32_t snek_runner_spawn(const uint8_t *bytes, size_t length, int32_t out, int32_t errors, int32_t cores) {
	size_t count = 0;
	for (size_t i = 0; i < length; i++) {
		count += bytes[i] == 0;
	}
	if (count == 0 || bytes[length - 1] != 0) {
		return -EINVAL;
	}
	char **words = calloc(count + 1, sizeof(char *));
	if (words == NULL) {
		return -ENOMEM;
	}
	const char *word = (const char *)bytes;
	for (size_t i = 0; i < count; i++) {
		words[i] = (char *)word;
		word += strlen(word) + 1;
	}

	// The worker reads the private request on stdin. Neither the host paths nor
	// the potentially large list of tracked files belong in exec's argument list.
	int input = -1;
	if (count > 2 && strcmp(words[1], "__step") == 0) {
		input = request_file();
		if (input < 0) {
			int error = errno;
			free(words);
			return -error;
		}
		size_t at = (const uint8_t *)words[2] - bytes;
		while (at < length) {
			ssize_t n = write(input, bytes + at, length - at);
			if (n < 0 && errno == EINTR) continue;
			if (n <= 0) {
				int error = n == 0 ? EIO : errno;
				close(input);
				free(words);
				return -error;
			}
			at += (size_t)n;
		}
		if (lseek(input, 0, SEEK_SET) < 0) {
			int error = errno;
			close(input);
			free(words);
			return -error;
		}
		// Keep the private request out of argv while retaining the marker that
		// tells the worker to read its stdin.
		words[2] = NULL;
	}

	int32_t child = spawn(words, out, errors, cores, input, NULL);
	if (input >= 0) close(input);
	free(words);
	return child;
}

int32_t snek_runner_spawn_at(const uint8_t *bytes, size_t length, const uint8_t *cwd_bytes, size_t cwd_length,
					 int32_t out, int32_t errors, int32_t cores) {
	(void)cores;
	if (cwd_length == 0 || memchr(cwd_bytes, 0, cwd_length) != NULL) return -EINVAL;
	char *cwd = malloc(cwd_length + 1);
	if (cwd == NULL) return -ENOMEM;
	memcpy(cwd, cwd_bytes, cwd_length);
	cwd[cwd_length] = 0;
	int frozen = freeze_inputs(cwd);
	if (frozen != 0) { free(cwd); return -frozen; }
	// Reuse the normal argument parser by copying the command into a NUL-terminated buffer.
	if (length == 0) { free(cwd); return -EINVAL; }
	uint8_t *copy = malloc(length);
	if (copy == NULL) { free(cwd); return -ENOMEM; }
	memcpy(copy, bytes, length);
	size_t count = 0;
	for (size_t i = 0; i < length; i++) count += copy[i] == 0;
	if (count == 0 || copy[length - 1] != 0) { free(copy); free(cwd); return -EINVAL; }
	char **words = calloc(count + 1, sizeof(char *));
	if (words == NULL) { free(copy); free(cwd); return -ENOMEM; }
	char *word = (char *)copy;
	for (size_t i = 0; i < count; i++) { words[i] = word; word += strlen(word) + 1; }
	int32_t child = start_at_direct(words, out, errors, cwd);
	free(words); free(copy); free(cwd);
	return child;
}

int32_t snek_runner_thaw(const uint8_t *cwd_bytes, size_t cwd_length) {
	if (cwd_length == 0 || memchr(cwd_bytes, 0, cwd_length) != NULL) return -EINVAL;
	char *cwd = malloc(cwd_length + 1);
	if (cwd == NULL) return -ENOMEM;
	memcpy(cwd, cwd_bytes, cwd_length);
	cwd[cwd_length] = 0;
	int error = thaw_inputs(cwd);
	free(cwd);
	return error == 0 ? 0 : -error;
}

int32_t snek_runner_link(const uint8_t *from, size_t from_length, const uint8_t *to, size_t to_length) {
	char *a = malloc(from_length + 1), *b = malloc(to_length + 1);
	if (a == NULL || b == NULL) { free(a); free(b); return -ENOMEM; }
	memcpy(a, from, from_length); a[from_length] = 0;
	memcpy(b, to, to_length); b[to_length] = 0;
	struct stat source;
	int regular = lstat(a, &source) == 0 && S_ISREG(source.st_mode);
	int immutable = regular && ((source.st_mode & 0777) == 0444 || (source.st_mode & 0777) == 0555);
	int error = immutable ? link(a, b) == 0 ? 0 : errno : symlink(a, b) == 0 ? 0 : errno;
	if (error == EXDEV && immutable) {
		int input = open(a, O_RDONLY | O_CLOEXEC);
		int output = open(b, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
		if (input < 0 || output < 0) {
			error = errno;
			if (input >= 0) close(input);
			if (output >= 0) close(output);
		} else {
			char buffer[1 << 16];
			error = 0;
			for (;;) {
				ssize_t read_count = read(input, buffer, sizeof(buffer));
				if (read_count == 0) break;
				if (read_count < 0) { error = errno; break; }
				for (ssize_t written = 0; written < read_count;) {
					ssize_t count = write(output, buffer + written, (size_t)(read_count - written));
					if (count <= 0) { error = count == 0 ? EIO : errno; break; }
					written += count;
				}
				if (error != 0) break;
			}
			if (error == 0 && fchmod(output, source.st_mode & 0111 ? 0555 : 0444) != 0) error = errno;
			close(input);
			close(output);
			if (error != 0) unlink(b);
		}
	}
	free(a); free(b);
	return error == 0 ? 0 : -error;
}

// Waits for a process that this one started. Returns the status that it exited with, or 256 and the signal that ended it, or a
// negative errno.
int32_t snek_runner_wait(int32_t process) {
	int status = 0;
	if (process <= 0) {
		return -EINVAL;
	}
	while (waitpid(process, &status, 0) < 0) {
		if (errno != EINTR) {
			return -errno;
		}
	}
	return WIFEXITED(status) ? WEXITSTATUS(status) : 256 + WTERMSIG(status);
}

int32_t snek_runner_wait_at(int32_t process) {
#ifdef __APPLE__
	// The trusted compiler shares our supervised group, just like a worker.
	return snek_runner_wait(process);
#else
	// Kill the private group while the zombie leader still pins its ID.
	siginfo_t info;
	if (process <= 0) return -EINVAL;
	while (waitid(P_PID, process, &info, WEXITED | WNOWAIT) < 0) {
		if (errno != EINTR) return -errno;
	}
	if (kill(-process, SIGKILL) < 0 && errno != ESRCH) return -errno;
	return snek_runner_wait(process);
#endif
}
