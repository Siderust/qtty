use qtty_core::length::Meters;

fn main() {
    // Transcendental functions require a dimensionless argument.
    let _ = Meters::new(1.0).exp();
}
