use qtty_core::length::Meters;

fn main() {
    // The dimensionless quotient is not a length.
    let q = Meters::new(1.0) / Meters::new(2.0);
    let _ = q + Meters::new(1.0);
}
