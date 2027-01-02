# [M] Wire Darwin networking hooks into mir2llvm hosted runtime

## Goal

Wire the upstream-modeled Darwin networking hooks (`kqueue`/`kevent`, `getifaddrs`, BSD UDP ECN/PKTINFO/DONTFRAG metadata, and Darwin `{get,set}sockopt_ip{,v6}_multicast_if`) from [`kixel-ai/rattle#252`](https://github.com/kixel-ai/rattle/issues/252) and [`kixel-ai/rattle#255`](https://github.com/kixel-ai/rattle/issues/255) into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) — unblocking macOS networking immediately when `rattle#252`/`#255` land without waiting on `m24` Windows runtime work.

Non-goals: Windows Winsock2/IOCP/UDP GSO+GRO networking (layers onto `mir2llvm/src/hosted_win.c` after [`/quest/m24/hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md) lands; tracked under [`#961`](https://github.com/kixel-ai/snek/issues/961) so Darwin networking is never blocked on `m24` and `m21` never depends on `m24`), already-pinned POSIX/Darwin BSD socket and 14 multicast sockopts (wired immediately in [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), Linux `NETLINK_ROUTE`/UDP offload/cBPF (tracked in [`hosted-linux-net-offload-and-netlink.md`](/quest/m21/hosted-linux-net-offload-and-netlink.md)), or silently emulating Darwin-only hooks on Linux/Windows.

## Plan

Verified baseline on `main`:
- [`mir2llvm/src/hosted.rs#L95-L103`](/mir2llvm/src/hosted.rs#L95-L103) accepts `LinuxX64`, `LinuxArm64`, and `MacArm64`, and [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md) establishes Darwin BSD `sockaddr`/`msghdr`/`cmsghdr`/`MSG_*` and 14 pinned multicast sockopts.
- Upstream [`kixel-ai/rattle#252`](https://github.com/kixel-ai/rattle/issues/252) (Darwin `kqueue`/`getifaddrs`/BSD UDP metadata) and [`kixel-ai/rattle#255`](https://github.com/kixel-ai/rattle/issues/255) (`IP{,V6}_MULTICAST_IF`) are open.

Implementation steps once `Required` and `Waiting` clear (bumping `[rattle].commit` and per-arch `stdlib` bundles if not already past the merged commits):

1. **Register Darwin networking hooks in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) and regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR hook names and `Crossing` signatures matching merged `kixel-ai/rattle#252` and `#255`, refusing Darwin-only `kqueue`/`getifaddrs` hooks fail-closed at translation time on Linux and Windows (naming the refused hook).
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()`.

2. **Implement Darwin networking hooks in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - Implement `kqueue`/`kevent` (handling `EVFILT_READ`/`EVFILT_WRITE`/`EVFILT_TIMER`/`EVFILT_USER`/`EVFILT_SIGNAL` per `#252`'s exact layout), `getifaddrs` interface-address enumeration (bounded caller buffer with explicit truncation/error reporting and `freeifaddrs` cleanup on every exit path), BSD UDP metadata (`IP_RECVTOS`/`IPV6_RECVTCLASS`/`IP_RECVPKTINFO`/`IPV6_RECVPKTINFO`/`IP_DONTFRAG`/`IPV6_DONTFRAG` `cmsg` translation), and Darwin `{get,set}sockopt_ip{,v6}_multicast_if`.
   - Reject unknown flags or out-of-range buffer sizes fail-closed (`-EINVAL`), and verify Darwin struct layouts with `_Static_assert` in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c).

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std` contracts in `kixel-ai/rattle#252`/`#255`. Keep MIR proofs strictly distinct from `mir2llvm` translation and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) for `MacArm64` IR generation, operand checks, and Linux cross-target refusal negative controls.
     - Run Darwin C (`test.c` in C17, C23, ASan/UBSan) and end-to-end hosted Rattle networking tests (`kqueue` socket+timer wakeup, `getifaddrs` loopback enumeration, UDP ECN/PKTINFO/`multicast_if` loopback) on real `aarch64-darwin`, plus Linux translation/refusal checks and `just fix` + `nix develop --command quest gate just ci`.

## Required

- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - establishes Darwin BSD `sockaddr`/`msghdr`/`cmsghdr`/sockopt translation and 14 pinned multicast sockopts

## Waiting

- kixel-ai/rattle: [`#252`](https://github.com/kixel-ai/rattle/issues/252) (Darwin `kqueue`/`getifaddrs`/BSD UDP metadata) and [`#255`](https://github.com/kixel-ai/rattle/issues/255) (`IP{,V6}_MULTICAST_IF`) land on `kixel-ai/rattle` `main`. Check `gh issue view 252 255 --repo kixel-ai/rattle --json state`.

## Related

- [Expand mir2llvm hosted Linux/macOS syscall parity (accept/listen/connect, epoll/kqueue, timerfd/eventfd/signalfd/inotify, flock, adjtimex, sockopts, getrusage)](https://github.com/kixel-ai/snek/issues/955) - kept in `Related` (not `Closes`) until both Darwin networking here and Linux `NETLINK_ROUTE` in `hosted-linux-net-offload-and-netlink.md` land
- [mir2llvm hosted runtime: add Windows target support and UDP offload/ECN/PKTINFO + SO_ATTACH_REUSEPORT_CBPF shims](https://github.com/kixel-ai/snek/issues/961) - kept in `Related` (not `Closes`) because `#961` also covers Linux UDP offload/cBPF and Windows Winsock2/IOCP (follow-up after `m24/hosted-windows-x64-runtime.md`)
- [mir2llvm hosted Linux & macOS runtime: add UDP multicast sockopts (IP_ADD_MEMBERSHIP, IP_MULTICAST_IF/TTL/LOOP, IPV6_*) and macOS getifaddrs parity](https://github.com/kixel-ai/snek/issues/975) - kept in `Related` (not `Closes`) until both Darwin `getifaddrs`/`multicast_if` here and Linux `multicast_if` in `hosted-linux-net-offload-and-netlink.md` land
- [Wire Linux UDP offload/ECN/PKTINFO/cBPF, multicast_if, and NETLINK_ROUTE syscalls into mir2llvm hosted runtime](/quest/m21/hosted-linux-net-offload-and-netlink.md) - Linux counterpart for `#955`, `#961`, and `#975`
- [Add Windows x86-64 hosted runtime to mir2llvm](/quest/m24/hosted-windows-x64-runtime.md) - establishes `hosted_win.c`, after which Windows Winsock2/IOCP/UDP GSO+GRO (`#961`) will be planned in `m24`

## Hosts

- linux - verifies cross-target IR translation and refusal tests in `just ci`
- macos - verifies Darwin `kqueue`, `getifaddrs`, BSD UDP metadata, and `multicast_if` on Apple Silicon
- aarch64
