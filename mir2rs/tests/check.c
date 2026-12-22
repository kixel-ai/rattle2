// Reads a line of hexadecimal for each case, and prints what FUNCTION returns for those bytes.
#include PROGRAM
#include <stdio.h>
#include <unistd.h>

int main(void) {
    // A wrong translation can loop forever. A right one takes well under a second.
    alarm(20);
    static char line[1 << 20];
    while (fgets(line, sizeof line, stdin)) {
        size_t len = strcspn(line, "\n") / 2;
        // An allocation of exactly this size, so that the sanitizer sees a read past the end.
        unsigned char *bytes = malloc(len);
        for (size_t i = 0; i < len; i++) {
            sscanf(line + 2 * i, "%2hhx", &bytes[i]);
        }
        printf("%llu\n", (unsigned long long)FUNCTION((struct core_slice_RefSlice__u8){bytes, len}));
        free(bytes);
    }
}
