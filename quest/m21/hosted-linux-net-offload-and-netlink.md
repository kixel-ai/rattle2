# [M] Wire Linux UDP offload/ECN/PKTINFO/cBPF, multicast_if, and NETLINK_ROUTE syscalls into mir2llvm hosted runtime

## Goal

Wire the Linux high-throughput networking, multicast-interface, and routing-table syscalls — `socket_netlink_route` (`AF_NETLINK`/`NETLINK_ROUTE`), `setsockopt_attach_reuseport_cbpf`, `{get,set}sockopt_udp_{segment,gro}`, `{get,set}sockopt_ip_{recvtos,pktinfo,mtu_discover,recverr}`, `{get,set}sockopt_ipv6_{recvtclass,recvpktinfo,mtu_discover,recverr}`, `SO_TIMESTAMPNS`/`SO_BUSY_POLL`/`SO_INCOMING_CPU`/`TCP_NOTSENT_LOWAT`, UDP `cmsg` metadata helpers, and `{get,set}sockopt_ip{,v6}_multicast_if` — into [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs), [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c), and [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) on `x86_64-linux` and `aarch64-linux`, refusing every Linux-only syscall fail-closed at translation time on `MacArm64`.

Non-goals: `sched_setaffinity` (owned exclusively by [`hosted-linux-perf-affinity-and-sandbox.md`](/quest/m21/hosted-linux-perf-affinity-and-sandbox.md) so this networking quest never collides with or waits on affinity work), already-pinned basic sockets/multicast/sockopts (wired immediately in [`hosted-sockets-events-timers-and-signals.md`](/quest/m21/hosted-sockets-events-timers-and-signals.md)), Darwin `kqueue`/`getifaddrs`/BSD UDP metadata (tracked in [`hosted-darwin-networking.md`](/quest/m21/hosted-darwin-networking.md)), Windows Winsock2/IOCP (follows [`/quest/m24/hosted-windows-x64-runtime.md`](/quest/m24/hosted-windows-x64-runtime.md)), Linux `io_uring` (tracked in [`hosted-linux-io-uring.md`](/quest/m21/hosted-linux-io-uring.md)), or silently emulating `NETLINK_ROUTE`/UDP GSO+GRO/cBPF on macOS or unsupported Linux kernels.

## Plan

Verified baseline on `main` and upstream `kixel-ai/rattle`:
- [`snek.toml#L17`](/snek.toml#L17) pins `kixel-ai/rattle` at `02de178b9799f273b1f11f84d6f565fd8d326263`, while [`mir2llvm/src/hosted.rs#L272-L306`](/mir2llvm/src/hosted.rs#L272-L306) wires only `setsockopt_nodelay` and `setsockopt_reuseaddr`.
- 11 Linux offload/cBPF sockopts (`setsockopt_attach_reuseport_cbpf`, `{get,set}sockopt_udp_{gro,segment}`, `{get,set}sockopt_ip_{recvtos,pktinfo,mtu_discover}`) have already landed on `kixel-ai/rattle` `main` (ahead of `02de178b`), waiting on the coordinated `[rattle].commit` bump in [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md).
- `socket_netlink_route` (`kixel-ai/rattle#248`), `{get,set}sockopt_ip{,v6}_multicast_if` (`kixel-ai/rattle#255`), and the remaining IPv6 ECN/PKTINFO/MTU/RECVERR and `SO_TIMESTAMPNS`/`SO_BUSY_POLL`/`SO_INCOMING_CPU`/`TCP_NOTSENT_LOWAT` sockopts (`kixel-ai/rattle` `m1/linux-quic-tcp-sockopts-affinity-netlink.md`) are still upstream-blocked.

Implementation steps once `Required` and `Waiting` clear (if `[rattle].commit` in [`snek.toml`](/snek.toml) does not yet include all merged upstream commits, bump `[rattle]` and rebuild per-arch `stdlib` bundles in this PR, honoring the `lower-relaxed-atomics-and-fences.md` ordering rule if `#56` is an ancestor):

1. **Extend `CALLS` and `MacArm64` refusal in [`mir2llvm/src/hosted.rs`](/mir2llvm/src/hosted.rs) + regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h):**
   - Add exact MIR syscall names and `Crossing` operand signatures matching the merged `kixel-ai/rattle` `std::os::linux` definitions for `socket_netlink_route`, `setsockopt_attach_reuseport_cbpf`, UDP GSO/GRO (`udp_segment`, `udp_gro`), IPv4/IPv6 ECN/PKTINFO/MTU/RECVERR sockopts, `SO_TIMESTAMPNS`/`SO_BUSY_POLL`/`SO_INCOMING_CPU`/`TCP_NOTSENT_LOWAT`, `cmsg` extensions (if distinct syscalls), and `{get,set}sockopt_ip{,v6}_multicast_if`.
   - Refuse every Linux-only syscall in this set at translation time on `NativeTarget::MacArm64`, naming the refused syscall.
   - Regenerate [`mir2llvm/src/hosted.h`](/mir2llvm/src/hosted.h) from `hosted::header()`.

2. **Implement Linux (`x86_64` + `aarch64`) shims in [`mir2llvm/src/hosted.c`](/mir2llvm/src/hosted.c):**
   - Implement direct raw Linux syscall passthrough via `result(syscall(...))` for `socket(AF_NETLINK, SOCK_RAW | ..., NETLINK_ROUTE)` and `setsockopt`/`getsockopt` (preserving exact `sock_fprog` cBPF pointer/length, `in_addr`/`in_pktinfo`/`in6_pktinfo`/`ip_mreqn` layouts, and raw kernel `-ENOPROTOOPT`/`-EOPNOTSUPP`/`-EINVAL`/`-EPERM` probe responses without silent emulation).
   - Audit every Linux sockopt/netlink/cmsg struct layout (`struct sock_fprog`, `struct sock_filter`, `struct sockaddr_nl`, `struct nlmsghdr`, `struct in_pktinfo`, `struct in6_pktinfo`, `struct cmsghdr`, `struct ip_mreqn`) across `x86_64-linux` and `aarch64-linux` via `_Static_assert` checks in [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c).

3. **Verification (proven vs tested):**
   - **Proven (64-bit Rattle MIR):** upstream `std::os::linux` contracts in `kixel-ai/rattle`. Keep MIR proofs strictly distinct from `mir2llvm` lowering and `hosted.c`.
   - **Tested only:**
     - Extend [`mir2llvm/tests/hosted/translate.rs`](/mir2llvm/tests/hosted/translate.rs) for every added syscall across `LinuxX64` and `LinuxArm64`, operand-mismatch rejection, and translation-time `MacArm64` refusal.
     - Extend [`mir2llvm/tests/hosted/test.c`](/mir2llvm/tests/hosted/test.c) (C17, C23, ASan/UBSan) exercising `socket_netlink_route` (bounded `RTM_GETLINK`/`RTM_GETADDR` or socket creation + close), loopback UDP with `IP_RECVTOS`/`IPV6_RECVTCLASS`/`IP_PKTINFO`/`IPV6_RECVPKTINFO`/`UDP_SEGMENT`/`UDP_GRO` (`sendmsg`/`recvmsg` `cmsg` round-trip, reporting raw `-ENOPROTOOPT` visibly if a kernel lacks GRO/GSO rather than silently skipping), `SO_ATTACH_REUSEPORT_CBPF` on a `SO_REUSEPORT` socket, `IP_MULTICAST_IF`/`IPV6_MULTICAST_IF`, and `SO_TIMESTAMPNS`/`TCP_NOTSENT_LOWAT`, plus `_Static_assert` layout checks on both `x86_64` and `aarch64`.
     - Run an end-to-end hosted Rattle fixture on `x86_64-linux` and `aarch64-linux`, update [`mir2llvm/tests/hosted/README.md`](/mir2llvm/tests/hosted/README.md), and pass `just fix` + `nix develop --command quest gate just ci`.

## Required

- [Wire pinned POSIX/Linux filesystem, locking, fcntl/dup, entropy, exit, accounting, and Landlock syscalls into mir2llvm hosted runtime](/quest/m21/hosted-posix-fs-lock-entropy-and-exit.md) - wires `#951`'s `symlink`/`readlink` syscalls so `#951` never auto-closes prematurely
- [Wire pinned sockets, sockopts, poll/epoll, timers, signals, and Darwin BSD socket translation into mir2llvm hosted runtime](/quest/m21/hosted-sockets-events-timers-and-signals.md) - wires `#951`'s `sendto`/`recvfrom` and `#961`'s `SO_REUSEPORT` foundation

## Waiting

- kixel-ai/rattle: [`#248`](https://github.com/kixel-ai/rattle/issues/248) (`NETLINK_ROUTE`), [`#255`](https://github.com/kixel-ai/rattle/issues/255) (`IP{,V6}_MULTICAST_IF`), and `m1/linux-quic-tcp-sockopts-affinity-netlink.md` (IPv6 ECN/PKTINFO/MTU/RECVERR and `SO_TIMESTAMPNS`/`SO_BUSY_POLL`/`SO_INCOMING_CPU`/`TCP_NOTSENT_LOWAT`) land on `kixel-ai/rattle` `main`, and the coordinated `[rattle].commit` bump in [`/quest/m12/authenticated-proved-mir-handoff.md`](/quest/m12/authenticated-proved-mir-handoff.md) lands (or `[rattle].commit` advances past all merged commits). Check `gh issue view 248 255 --repo kixel-ai/rattle --json state` and inspect `kixel-ai/rattle` `main` `linux.rt` for `socket_netlink_route`, `setsockopt_ip_multicast_if`, and `setsockopt_ipv6_recvtclass`.

## Closes

- [mir2llvm hosted.rs/hosted.c: wire proved symlink/readlink, UDP sendto/recvfrom, and Linux NETLINK_ROUTE syscalls](https://github.com/kixel-ai/snek/issues/951)

## Related

- [Consume authenticated MirFile header and conditional verdict --mir from kixel-ai/rattle](/quest/m12/authenticated-proved-mir-handoff.md) - coordinates the `[rattle].commit` bump bringing the 11 already-merged Linux offload/cBPF sockopts into `snek`
- [Wire Darwin networking hooks into mir2llvm hosted runtime](/quest/m21/hosted-darwin-networking.md) - Darwin networking counterpart for `#955`, `#961`, and `#975`
- [Wire Linux perf, CPU affinity, namespace-sandbox, and extended Command syscalls into mir2llvm hosted runtime](/quest/m21/hosted-linux-perf-affinity-and-sandbox.md) - exclusive owner of `sched_setaffinity`
- [Expand mir2llvm hosted Linux/macOS syscall parity (accept/listen/connect, epoll/kqueue, timerfd/eventfd/signalfd/inotify, flock, adjtimex, sockopts, getrusage)](https://github.com/kixel-ai/snek/issues/955) - shares `socket_netlink_route`
- [mir2llvm hosted runtime: add Windows target support and UDP offload/ECN/PKTINFO + SO_ATTACH_REUSEPORT_CBPF shims](https://github.com/kixel-ai/snek/issues/961) - shares Linux UDP offload/ECN/PKTINFO/cBPF
- [mir2llvm hosted Linux & macOS runtime: add UDP multicast sockopts (IP_ADD_MEMBERSHIP, IP_MULTICAST_IF/TTL/LOOP, IPV6_*) and macOS getifaddrs parity](https://github.com/kixel-ai/snek/issues/975) - shares Linux `IP{,V6}_MULTICAST_IF`

## Hosts

- linux
- macos - verifies fail-closed translation-time refusal of Linux-only netlink/offload/cBPF syscalls on `MacArm64`
- x86_64
- aarch64
