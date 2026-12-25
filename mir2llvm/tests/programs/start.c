// Where a test program starts, in place of what a system's SDK has for that. macOS and iOS need none.

#include <stddef.h>
#include <stdint.h>

int main(void);

#if defined(_WIN32)

_Noreturn void exit(int code);
_Noreturn void start(void) { exit(main()); }

#else

#if defined(__ANDROID__)
_Noreturn void __libc_init(void *arguments, void (*at_exit)(void), int (*main)(void), const void *structors);
static const uintptr_t none[8];
__attribute__((used)) _Noreturn static void begin(void *arguments) { __libc_init(arguments, NULL, main, none); }
#else
_Noreturn void __libc_start_main(int (*main)(void), int count, void *values, void *first, void *last, void *loader, void *stack);
__attribute__((used)) _Noreturn static void begin(uintptr_t *arguments) {
  __libc_start_main(main, (int)arguments[0], arguments + 1, NULL, NULL, NULL, arguments);
  __builtin_trap();
}
#endif

// The system leaves the arguments on the stack.
#if defined(__aarch64__)
__asm__(".globl _start\n_start:\n  mov x29, #0\n  mov x30, #0\n  mov x0, sp\n  b begin\n");
#else
__asm__(".globl _start\n_start:\n  xor %ebp, %ebp\n  mov %rsp, %rdi\n  and $-16, %rsp\n  call begin\n");
#endif

#endif
