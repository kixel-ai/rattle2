// Tries the two axioms about `process.c`, for `rattle/test_runner.sh`, with sanitizers.

#include "process.c"

#include <stdio.h>

#define CHECK(it) ((it) ? (void)0 : (printf("%d: %s\n", __LINE__, #it), exit(1)))
#define SPAWN(words, out, errors, cores) snek_runner_spawn((const uint8_t *)(words), sizeof(words) - 1, out, errors, cores)

// What the shell exits with for this script.
#define RUN(script) snek_runner_wait(SPAWN("sh\0-c\0" script "\0", -1, 2, -1))

int main(void) {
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
