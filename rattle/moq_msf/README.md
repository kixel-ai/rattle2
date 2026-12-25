# MSF catalogs

<!-- proven -->
| Claim | How we know |
|---|---|
| What a track of an [MSF catalog](#msf-catalogs) is, and that a name stands for one track. Init data that is written is read again | **Proven** by Rattle, about [`moq_msf`](.)'s MIR, [in detail](#msf-catalogs) |
| `moq_msf` decides the same as moq's Rust. moq's TypeScript [doesn't always](#where-moqs-rust-and-typescript-differ) | **Tested**, [in detail](#msf-catalogs) |
<!-- /proven -->

A broadcast lists its tracks in a catalog, as JSON. [`moq_msf`](.) ports what moq's [`moq-msf`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-msf/src/lib.rs) and [the reader in `moq-mux`](https://github.com/moq-dev/moq/blob/b4a2b70402c241f63eccb6137e95ab20c5137caa/rs/moq-mux/src/catalog/msf/consumer.rs) decide about it: which are valid, and which of their tracks a player can choose. It takes and gives plain values. moq doesn't use it yet.

| [Function](src) | **Proven** by Rattle, about the MIR |
|---|---|
| All of them | Each ends and none panics or overflows, on any values |
| `read` finds each track's init data, which may be in a list that tracks share | It accepts exactly the catalogs where no two entries have one identifier, each reference leads to an inline entry, a track that says its data twice says the same, and the data has at most 32 MiB in all. It gives each track that data |
| `write` moves init data into that list | `read` accepts it and gives each track the same data, if that has at most 32 MiB in all |
| `list` says what each track is | Of the tracks with one name at most one is listed, the last. It is listed exactly if its role, codec and packaging say so. The join interval is the longest group of the audio and video, if each says one above 0 |
| `Packaging` and `Role` | Each name has one meaning, and what is written reads as the same |
| `read_group` and `write_group` | A whole number of milliseconds up to 2^53 - 1 reads back as it was written. Any other duration is written as the next whole millisecond, or refused if that is too large |
| `fits` and `renditions_fit` | At most 1 MiB of JSON, and 256 tracks with a role, a whole MPEG-2 multiplex aside |

**Not proven, only tested:** which reason a refusal gives, which namespaces lead somewhere and where, which names are reserved, versions, durations and frame rates that are floats, where an audio track's numbers come from, and that `list` refuses only what it must.

**It does the same as moq's own crates**, by [`just parity moq_msf`](../../parity/msf/src): on 4 million random inputs of each of three kinds, and on 32 MiB of init data and a byte more. [1,481 inputs](moq.txt) are recorded, where Rattle's interpreter and our Rust give the same answers.

What stays in Rust, and is trusted: JSON, base64, how a `jitter` or `delay` is read, whether a codec's text is valid, and what an init segment says.

## Where moq's Rust and TypeScript differ

`moq_msf` does what the Rust does. `just msf-js` asks both about moq's fuzz seeds, its shared `catalog-names.json` and 200,000 random catalogs. We reported [what we found](https://github.com/moq-dev/moq/issues/13513), with an input for each:

| | Rust | TypeScript |
|---|---|---|
| Audio outside CMAF with no sample rate or channels, and no init data for a codec that is known | Refuses | Assumes 48 kHz and 2 channels |
| The same, with a malformed OpusHead or AudioSpecificConfig | Refuses | Assumes 48 kHz and 2 channels |
| CMAF without init data | Refuses | Leaves out the track |
| CMAF with init data that is no init segment, or one without the video's codec | Refuses | Lists the track |
| Video or audio with init data that isn't base64 | Refuses | Leaves out CMAF, and lists any other |
| Base64 without its padding | Refuses | Reads it |
| Video or audio with no codec | Refuses | Leaves out the track |
| A malformed video codec | Refuses | Lists the track |
| A count too large for its type | Refuses | Reads it |
| A count with a fraction, even `1.0` | Refuses | Reads `1.0`, and refuses others only in the size, sample rate or bitrate of a track that it lists |
| `null` for an optional member | Reads it as absent | Refuses |
| `mpeg2tsPcrPid` outside 1 to 8190 | Reads it | Refuses |
| `mpeg2tsMuxRate` or `generatedAt` over 2^53 - 1 | Reads it | Refuses |
| `bitrate`, `jitter` or `delay` over 2^53 - 1, in a track that is listed | Reads it | Refuses |
| Text with the codec `""` | Lists the track | Refuses |
| Video with the codec `""` and a size of 0 | Refuses | Leaves out the track |
| `maxGroupDuration` of all audio and video | The longest is the catalog's join interval, `sync.interval` | Ignored |
| Video or audio with the codec `""` | Lists the track | Leaves it out |
| Text in a packaging that has no container | Lists it, with an unknown container | Leaves it out |
| Role `""` with a codec of text | Lists it as text | Leaves it out |
| CMAF text with the `initData` `""` | Lists it | Leaves it out |
| Video with the `initData` `""` | An empty description | No description |
| `delay` 0 | 0 | Absent |
| `channelConfig` over 32 bits | No number, so from the init data | 4294967296 channels |
| CMAF audio with no sample rate or channels | From the init segment | Assumes 48 kHz and 2 channels |
| Writing over 32 MiB of init data | [Writes what it then refuses](https://github.com/moq-dev/moq/issues/13512) | Refuses |

A refusal is of the whole catalog.
