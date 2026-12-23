# [L] Port and prove moq-hls's export

## Goal

The numbering of segments, the window of a rendition and the text of its playlists are proven: every rendition cuts at the same grid, a segment's number never changes, and a playlist only lists segments that can be read.

## Plan

- Port what `moq-hls`'s `export` decides (`grid`, `segments`, `rendition`, `renditions`, `include`, `driver`, `playlist`, `master` and `mpd`) to crates of under 1,000 lines. HTTP, storage and tasks stay in Rust. Build on [`rattle/hls`](/README.md#locks), which has the levels of its locks, or show that one owner needs none.
- **Prove** that numbers follow from timestamps alone and rise without a hole, that the window only moves forward, that a part belongs to one segment, that each URI in a playlist names a segment in the window, and that text from a catalog is escaped.
- Take the `klaw` models of `grid`, `segments`, `renditions` and `driver` as statements to prove for any length.
- Compare playlists and MPDs with `moq-hls`, byte for byte, on its test streams and random ones with sparse groups, long groups and tracks that stall. Test the translation in debug, release, ASan and Miri.
- Plant a segment that is numbered by position, a window that drops a segment too early and a label that isn't escaped.

## Hosts

- linux - Rattle only runs on x86-64 Linux
- x86_64
