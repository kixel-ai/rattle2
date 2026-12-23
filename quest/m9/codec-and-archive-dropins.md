# [M] Finish the H.265, AV1 and archive ports, so that they can replace the originals

## Goal

A caller in Rust can read every field that `kodecs-h265` has, parse an AV1 sequence header, and use what was left of `moq-archive`'s logic, all proven never to panic.

## Plan

- **`kodecs_h265`:** make `Vps`, `Sps`, `Pps` and `SliceHeader` plain structs with `pub` fields. Where a proof needs an invariant, give the field a getter instead of dropping the invariant. The comparison with `kodecs` then reads these fields, and the trace goes away.
- **AV1:** port `OBU_SEQUENCE_HEADER` of `moq-mux`'s `codec/av1` to a small crate beside `moq_mux_core`, with its fields of variable length and its loop over operating points. Prove that it ends, never panics and reads only its input, and compare it with `moq-mux` on real headers and random ones.
- **Archive:** a companion crate on `moq_archive` for what [issue 75](https://github.com/kixel-ai/rattle2/issues/75) lists: writing objects and skip records, with a proof that reading gives back what was written, what retention deletes by age, which objects hold a group or are around a time, groups that a deletion tore, and a late record that turns lost groups into skipped ones. The JSON of `.info` and `end` stays in Rust. Compare it with `moq-archive` as [`just archive`](/parity/archive) does.
- **README:** a group is in one track, and can't be shown in two. Say that in place of the dead link under "What differs from `moq-net`".
- Plant bugs in each part, such as a bit too few in an AV1 field and a deletion one object too early. Each is refused by Rattle or seen by the recorded inputs.

## Closes

- [Give Rust the fields of kodecs_h265's parameter sets and slice headers](https://github.com/kixel-ai/rattle2/issues/79)
- [Port and prove AV1 OBU_SEQUENCE_HEADER bitfield parsing](https://github.com/kixel-ai/rattle2/issues/76)
- [Port remaining non-JSON moq-archive sans-IO helpers in a companion crate](https://github.com/kixel-ai/rattle2/issues/75)
- [README links the dropped quest for one group in two tracks](https://github.com/kixel-ai/rattle2/issues/84)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
