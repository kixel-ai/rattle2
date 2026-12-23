//! What each of the others has of `std`.

fn main() {
    parity_size::answer(|first, rest| (first == 0).then(|| rest.to_vec()));
}
