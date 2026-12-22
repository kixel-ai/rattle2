# rattle2

Experiments that compile [Rattle](https://github.com/anthropics/rattle)'s MIR to other languages, starting with C.

Rattle proves a program, but only compiles it for x86-64 Linux. Its MIR is small and structured, so translating it to C could take a proven function to any platform, and through [rust2](https://github.com/kixel-ai/rust2) to any language.

**The translator is tested, not proven.** Rattle's proof covers the MIR that goes in, not the code that comes out.

This is an unofficial experiment, not affiliated with Anthropic. Plans are in [quest/](quest/README.md).
