//! Whole streams, decoded by oxideav-aac with its own kernels in `f64` and with ours in their place, and by FFmpeg.

use std::fs;
use std::path::Path;

use oxideav_aac::adts::AdtsHeader;
use oxideav_aac::decode::StreamDecoder;
use oxideav_aac::hooks;

use crate::errors::Errors;
use crate::hooks::OURS;

/// What ISO/IEC 14496-26 allows a decoder of full accuracy, beside a reference whose full scale is 1.
const RMS: f64 = 1.0 / 32768.0 / 3.464_101_615_137_754_6;
const LARGEST: f64 = 1.0 / 16384.0;

fn decode(stream: &[u8]) -> Vec<f64> {
    let mut decoder = StreamDecoder::new();
    decoder.set_float_pcm_capture(true);
    let (mut at, mut samples) = (0, vec![]);
    while at < stream.len() {
        let (header, _) = AdtsHeader::parse(&stream[at..]).expect("a header");
        let end = at + usize::from(header.aac_frame_length);
        decoder
            .decode_adts_frame(&stream[at..end])
            .expect("a frame");
        samples.extend(decoder.last_pcm_f64().expect("samples"));
        at = end;
    }
    samples
}

/// For each `NAME.aac` with the samples of FFmpeg's decoder in `NAME.f32`, prints how far each is from oxideav-aac in `f64`.
pub fn compare(folder: &Path) {
    let mut names: Vec<_> = fs::read_dir(folder)
        .expect("a folder")
        .map(|it| it.expect("a file").path())
        .collect();
    names.retain(|it| it.extension().is_some_and(|it| it == "aac"));
    names.sort();
    assert!(!names.is_empty(), "{} has no streams", folder.display());
    println!("allowed: rms {RMS:.3e}, largest {LARGEST:.3e}");
    for path in names {
        let name = path.file_stem().expect("a name").display();
        let stream = fs::read(&path).expect("a stream");
        hooks::set(None);
        let exact = decode(&stream);
        hooks::set(Some(OURS));
        let ours = decode(&stream);
        hooks::set(None);
        assert_eq!(ours.len(), exact.len(), "{name}");
        let mut errors = Errors::default();
        ours.iter()
            .zip(&exact)
            .for_each(|(ours, exact)| errors.add(*ours, *exact));
        print!(
            "{name}: {} samples, ours rms {:.3e}, largest {:.3e}",
            exact.len(),
            errors.rms(),
            errors.largest
        );
        assert!(errors.rms() < RMS && errors.largest < LARGEST, "{name}");
        if let Ok(theirs) = fs::read(path.with_extension("f32")) {
            let theirs: Vec<_> = theirs
                .as_chunks()
                .0
                .iter()
                .map(|it| f64::from(f32::from_le_bytes(*it)))
                .collect();
            let mut errors = Errors::default();
            theirs
                .iter()
                .zip(&exact)
                .for_each(|(theirs, exact)| errors.add(*theirs, *exact));
            print!(
                ", FFmpeg's {} rms {:.3e}, largest {:.3e}",
                theirs.len(),
                errors.rms(),
                errors.largest
            );
        }
        println!();
    }
}
