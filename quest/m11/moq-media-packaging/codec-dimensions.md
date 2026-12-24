# [M] Find a video's size in its codec record or keyframe

## Goal

The fMP4 writer declares a video whose catalog has no size, as `moq-mux` does, by the size that its codec record or a keyframe says. With that, `Export` and `Muxer` have nothing left to port but their IO.

## Plan

- **Port** `codec_dimensions` and `in_band_dimensions` of [`source.rs`](https://github.com/moq-dev/moq/blob/2e5af74809cea837435169bdcf2351b4b88d3d07/rs/moq-mux/src/container/source.rs) to a small crate beside `mux_init`, as one function from a codec, its record and a payload to a size:
  - **H.264 and H.265:** the sequence parameter set in the `avcC` or `hvcC` record, or the last one in a keyframe that carries its own. Read it by `kodecs_h264` and `kodecs_h265`.
  - **AV1:** the sequence header by `av1_sequence`, and the first frame's header if that has its own size (`frame_size`).
  - **VP8 and VP9:** the header of a keyframe. We have no reader for either, and each is a few fields.
- **Then `Muxer`:** `picture_size`, and an init segment that waits for a keyframe while nothing says the size.
- **Prove** that it ends, never panics and reads only its input, and that a size is never 0 in either direction. That the size is the right one is only tested.
- **Compare** with `moq-mux` on its fixtures, on real streams whose size changes, and on random bytes, and test the translation as for the other parts. Plant a size without its cropping, and one from the first of two parameter sets.
- Say in the README what is left in Rust.

## Required

- [The rest of the H.265, AV1 and archive ports](/quest/m9/codec-and-archive-dropins.md) - has H.265's fields and AV1's sequence header
- [Follow a changing catalog](/quest/m11/moq-media-packaging/fmp4-export-catalog.md) - describes a track by its keyframe, and changes the same files

## Closes

- [Port the rest of moq-mux's fMP4 Export: catalog changes, the init deadline and sizes from codec records](https://github.com/kixel-ai/rattle2/issues/190)

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
