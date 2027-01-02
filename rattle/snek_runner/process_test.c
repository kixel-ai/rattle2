// Tries the four axioms about `process.c`, for `rattle/test_runner_regressions.sh`, with sanitizers.

#include "process.c"

#include <stdio.h>

#define CHECK(it) ((it) ? (void)0 : (printf("%d: %s\n", __LINE__, #it), exit(1)))
#define SPAWN(words, out, errors, cores) snek_runner_spawn((const uint8_t *)(words), sizeof(words) - 1, out, errors, cores)
#define SPAWN_AT(words, cwd, out, errors, cores) snek_runner_spawn_at((const uint8_t *)(words), sizeof(words) - 1, (const uint8_t *)(cwd), sizeof(cwd) - 1, out, errors, cores)

// What the shell exits with for this script.
#define RUN(script) snek_runner_wait(SPAWN("sh\0-c\0" script "\0", -1, 2, -1))

#ifdef __APPLE__
int main(void) {
	// Stop the child before inspecting its group. Interrupting the runner
	// signals this group, so a compiler in a private group would escape.
	char folder[] = "/tmp/snek-runner-XXXXXX";
	CHECK(mkdtemp(folder) != NULL);
	pid_t child = SPAWN_AT("/bin/sh\0-c\0kill -STOP $$\0", folder, -1, 2, -1);
	CHECK(child > 0);
	int status;
	CHECK(waitpid(child, &status, WUNTRACED) == child && WIFSTOPPED(status));
	pid_t group = getpgid(child);
	CHECK(kill(child, SIGKILL) == 0);
	CHECK(snek_runner_wait_at(child) == 256 + SIGKILL);
	CHECK(group == getpgrp());
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	CHECK(rmdir(folder) == 0);
	return 0;
}
#else
int main(int argc, char **argv) {
	if (argc == 2 && strcmp(argv[1], "__step") == 0) {
		char text[16] = {0};
		ssize_t size = read(STDIN_FILENO, text, sizeof(text) - 1);
		return size == 8 && strcmp(text, "exit 7\n") == 0 && text[7] == '\0' ? 7 : 1;
	}
	if (argc == 2 && strcmp(argv[1], "__group") == 0) {
		return getpgrp() == getpgid(getppid()) ? 0 : 1;
	}
	// Without a last NUL, a word would go on past the end.
	CHECK(snek_runner_spawn(NULL, 0, -1, -1, -1) == -EINVAL);
	CHECK(snek_runner_spawn((const uint8_t *)"true", 4, -1, -1, -1) == -EINVAL);
	CHECK(SPAWN("no-such-program\0", -1, -1, -1) == -ENOENT);
	CHECK(SPAWN("\0", -1, -1, -1) == -ENOENT);
	CHECK(SPAWN("true\0", 1000, -1, -1) == -EBADF);
	CHECK(snek_runner_wait(0) == -EINVAL);
	CHECK(snek_runner_wait(-1) == -EINVAL);
	CHECK(snek_runner_wait(getppid()) == -ECHILD);

	CHECK(RUN("exit 0") == 0);
	CHECK(RUN("exit 255") == 255);
	CHECK(RUN("kill -9 $$") == 256 + SIGKILL);
	// An empty word stays one.
	CHECK(snek_runner_wait(SPAWN("sh\0-c\0[ $# = 2 ] && [ -z \"$1\" ]\0sh\0\0b\0", -1, 2, -1)) == 0);
	CHECK(RUN("[ -z \"$(cat)\" ]") == 0);
	// The worker receives words after __step on stdin, keeping host paths out
	// of argv while preserving the command's status.
	CHECK(snek_runner_wait(SPAWN("/proc/self/exe\0__step\0exit 7\n\0", -1, 2, -1)) == 7);
	// A child stays in the runner's group, so the parent can interrupt the
	// worker and all of its descendants together.
	CHECK(snek_runner_wait(SPAWN("/proc/self/exe\0__group\0", -1, 2, -1)) == 0);
	char folder[] = "/tmp/snek-runner-XXXXXX";
	CHECK(mkdtemp(folder) != NULL);
	CHECK(snek_runner_wait_at(SPAWN_AT("/proc/self/exe\0__group\0", folder, -1, 2, -1)) == 1);
	// It has the allocator's settings and no core files.
	CHECK(snek_runner_wait_at(SPAWN_AT("sh\0-c\0[ -n \"$GLIBC_TUNABLES\" ] && [ \"$(ulimit -c)\" = 0 ]\0", folder, -1, 2, -1)) == 0);
	// The direct child has its own group. Reap it only after killing that group,
	// so a descendant holding the output pipe cannot survive the step.
	int direct[2];
	CHECK(pipe2(direct, O_CLOEXEC) == 0);
	CHECK(snek_runner_wait_at(SPAWN_AT("sh\0-c\0sleep 30 & exit 0\0", folder, direct[1], 2, -1)) == 0);
	close(direct[1]);
	char drained[1];
	CHECK(read(direct[0], drained, sizeof(drained)) == 0);
	close(direct[0]);
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	char link[sizeof(folder) + 8];
	snprintf(link, sizeof(link), "%s/link", folder);
	CHECK(snek_runner_link((const uint8_t *)"target", 6, (const uint8_t *)link, strlen(link)) == 0);
	char target[16] = {0};
	CHECK(readlink(link, target, sizeof(target) - 1) == 6 && strcmp(target, "target") == 0);
	unlink(link);
	char source[sizeof(folder) + 8];
	snprintf(source, sizeof(source), "%s/source", folder);
	int source_fd = open(source, O_WRONLY | O_CREAT | O_TRUNC, 0444);
	// The umask may have taken bits, and only 0444 and 0555 are hard-linked.
	CHECK(source_fd >= 0 && write(source_fd, "input", 5) == 5 && fchmod(source_fd, 0444) == 0);
	close(source_fd);
	char staged[sizeof(folder) + 9];
	snprintf(staged, sizeof(staged), "%s/staged", folder);
	CHECK(snek_runner_link((const uint8_t *)source, strlen(source), (const uint8_t *)staged, strlen(staged)) == 0);
	struct stat before, after;
	CHECK(stat(source, &before) == 0 && stat(staged, &after) == 0);
	CHECK(before.st_ino == after.st_ino && (after.st_mode & 0777) == (before.st_mode & 0777));
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	CHECK(stat(source, &after) == 0 && (after.st_mode & 0777) == (before.st_mode & 0777));
	// Starting a step freezes what is staged, and leaves the inode of the cache
	// alone, both among the inputs and in proofs.
	char proofs[sizeof(folder) + 8], proof[sizeof(folder) + 16];
	snprintf(proofs, sizeof(proofs), "%s/proofs", folder);
	snprintf(proof, sizeof(proof), "%s/staged", proofs);
	CHECK(mkdir(proofs, 0700) == 0 && snek_runner_link((const uint8_t *)source, strlen(source), (const uint8_t *)proof, strlen(proof)) == 0);
	CHECK(stat(source, &before) == 0 && before.st_nlink == 3);
	CHECK(snek_runner_wait_at(SPAWN_AT("true\0", folder, -1, 2, -1)) == 0);
	CHECK(stat(source, &after) == 0 && after.st_nlink == 3 && after.st_mode == before.st_mode);
	CHECK(after.st_ctim.tv_sec == before.st_ctim.tv_sec && after.st_ctim.tv_nsec == before.st_ctim.tv_nsec);
	CHECK(stat(proof, &after) == 0 && after.st_ino == before.st_ino);
	// A file of its own is made read-only, and a shared one that isn't is refused.
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	CHECK(unlink(proof) == 0);
	int proof_fd = open(proof, O_WRONLY | O_CREAT | O_EXCL, 0600);
	CHECK(proof_fd >= 0);
	close(proof_fd);
	CHECK(snek_runner_wait_at(SPAWN_AT("true\0", folder, -1, 2, -1)) == 0);
	CHECK(stat(proof, &after) == 0 && (after.st_mode & 0777) == 0444);
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	CHECK(chmod(source, 0644) == 0);
	CHECK(SPAWN_AT("true\0", folder, -1, 2, -1) == -EPERM);
	CHECK(stat(source, &after) == 0 && (after.st_mode & 0777) == 0644);
	CHECK(snek_runner_thaw((const uint8_t *)folder, strlen(folder)) == 0);
	unlink(proof);
	rmdir(proofs);
	unlink(staged);
	unlink(source);
	rmdir(folder);

	// As Rattle's start leaves them.
	signal(SIGPIPE, SIG_IGN);
	sigset_t all;
	sigfillset(&all);
	sigprocmask(SIG_BLOCK, &all, NULL);
	CHECK(RUN("kill -PIPE $$; exit 3") == 256 + SIGPIPE);

	int ends[2];
	CHECK(pipe2(ends, O_CLOEXEC) == 0);
	CHECK(snek_runner_wait(SPAWN("sh\0-c\0echo out; echo core >&5\0", ends[1], 2, ends[1])) == 0);
	// The child has no other descriptor of ours, and this has the only end that can write.
	CHECK(RUN("[ ! -e /proc/self/fd/5 ]") == 0);
	close(ends[1]);
	char text[16] = {0};
	CHECK(read(ends[0], text, sizeof(text)) == 9 && strcmp(text, "out\ncore\n") == 0);
	CHECK(read(ends[0], text, sizeof(text)) == 0);
	return 0;
}
#endif
