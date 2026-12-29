// What a program on Windows gets from Visual Studio's own library as it is linked. A shared library of ours has this in its place, and
// a static one leaves it to the program.

// LLVM asks for it wherever a float is.
int _fltused = 1;

#ifdef MIR2LLVM_TLS
// LLVM addresses a local by its offset from the start of .tls. COFF sorts .tls before LLVM's .tls$ and .tls$ZZZ after it.
// lld-link puts _tls_used in the PE directory. The loader sets the index and copies this range for each thread, even without DllMain.
static __attribute__((section(".tls"))) char first;
static __attribute__((section(".tls$ZZZ"))) char last;
unsigned long _tls_index;
const struct {
  void *start, *end, *index, *callbacks;
  unsigned zero_fill, characteristics;
} _tls_used = {&first, &last, &_tls_index, 0, 0, 0};
#endif

// Windows adds a page to a stack only if the one before was touched. A function with more than a page of its own calls this first, with
// how much it wants, and every register stays as it is but for those that a call may change on the way.
#if defined(__x86_64__)
// RAX has the bytes.
__asm__(".globl __chkstk\n"
        "__chkstk:\n"
        "  push %r10\n"
        "  push %r11\n"
        "  lea 24(%rsp), %r10\n"
        "  mov %rax, %r11\n"
        "1:\n"
        "  cmp $4096, %r11\n"
        "  jb 2f\n"
        "  sub $4096, %r10\n"
        "  test %r10, (%r10)\n"
        "  sub $4096, %r11\n"
        "  jmp 1b\n"
        "2:\n"
        "  sub %r11, %r10\n"
        "  test %r10, (%r10)\n"
        "  pop %r11\n"
        "  pop %r10\n"
        "  ret\n");
#elif defined(__aarch64__)
// X15 has a 16th of the bytes.
__asm__(".globl __chkstk\n"
        "__chkstk:\n"
        "  mov x17, sp\n"
        "  lsl x16, x15, #4\n"
        "1:\n"
        "  cmp x16, #4096\n"
        "  b.lo 2f\n"
        "  sub x17, x17, #4096\n"
        "  ldr xzr, [x17]\n"
        "  sub x16, x16, #4096\n"
        "  b 1b\n"
        "2:\n"
        "  sub x17, x17, x16\n"
        "  ldr xzr, [x17]\n"
        "  ret\n");
#endif
