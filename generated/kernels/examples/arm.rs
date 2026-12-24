use std::{hint::black_box, time::Instant};
fn time(name: &str, data: &[f32], run: impl Fn(&mut Vec<f32>)) {
    let mut all = Vec::new();
    for _ in 0..15 {
        let start = Instant::now();
        for _ in 0..5000 {
            let mut it = data.to_vec();
            run(black_box(&mut it));
            black_box(&it);
        }
        all.push(start.elapsed().as_nanos() as f64 / 5000.0);
    }
    all.sort_by(f64::total_cmp);
    println!("{name} {:.0} ns ({:.0} to {:.0})", all[7], all[0], all[14]);
}
fn scan(name: &str, run: impl Fn(&[u8]) -> Option<usize>) {
    let mut bytes: Vec<u8> = (0..30_000u64).map(|it| (it.wrapping_mul(0x5851f42d4c957f2d) >> 56) as u8 | 1 << (it % 3)).collect();
    let end = bytes.len();
    bytes.extend([0, 0, 1]);
    let start = Instant::now();
    for _ in 0..20_000 { assert_eq!(run(black_box(&bytes)), Some(end)); }
    println!("{name} {:.0} ns", start.elapsed().as_nanos() as f64 / 20_000.0);
}
fn main() {
    let peaks: Vec<f32> = (0..480).map(|it| (it as f32 * 0.1).sin().abs()).collect();
    let levels: Vec<f32> = (0..480).map(|it| it as f32 * -0.1).collect();
    time("decibels_faithful", &peaks, |it| kernels::decibels(it));
    time("decibels_std", &peaks, |it| it.iter_mut().for_each(|it| *it = 20.0 * it.max(1e-9).log10()));
    time("amplitudes_faithful", &levels, |it| kernels::amplitudes(it));
    time("amplitudes_std", &levels, |it| it.iter_mut().for_each(|it| *it = 10f32.powf(*it / 20.0)));
    scan("code_simd", kernels::find);
    scan("code_find_byte", kernels::find_by_byte);
    scan("code_loop", |it| moq_mux_core::find_start_code(it).map(|it| it.at()));
    scan("code_memchr", |it| memchr::memmem::find(it, &[0, 0, 1]));
}
