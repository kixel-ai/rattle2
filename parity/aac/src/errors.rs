//! How far numbers are from others.

#[derive(Default)]
pub struct Errors {
    pub largest: f64,
    squares: f64,
    exact_squares: f64,
    count: u64,
}

impl Errors {
    pub fn add(&mut self, ours: f64, exact: f64) {
        let error = (ours - exact).abs();
        self.largest = self.largest.max(error);
        self.squares += error * error;
        self.exact_squares += exact * exact;
        self.count += 1;
    }

    /// The root of the mean square of the errors.
    pub fn rms(&self) -> f64 {
        (self.squares / self.count as f64).sqrt()
    }

    /// And that of the exact numbers.
    pub fn size(&self) -> f64 {
        (self.exact_squares / self.count as f64).sqrt()
    }

    /// Prints both beside the size of the exact numbers, and fails if they are larger than that of `f32`'s own rounding by much.
    pub fn check(&self, name: &str) {
        let [rms, largest] = [self.rms(), self.largest].map(|it| it / self.size());
        println!(
            "{name}: rms {rms:.3e}, largest {largest:.3e}, both relative to the rms of {} exact numbers",
            self.count
        );
        assert!(
            rms < 3e-7 && largest < 5e-6,
            "{name} is further from the exact numbers than f32 has to be"
        );
    }
}
