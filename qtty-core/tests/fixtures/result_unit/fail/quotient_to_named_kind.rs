use qtty_core::length::Meters;
use qtty_core::units::dimensionless::OpticalDepth;

fn main() {
    // A structural quotient has the generic dimensionless kind; a named kind
    // needs an explicit modeling assertion.
    let q = Meters::new(1.0) / Meters::new(2.0);
    let _ = q.to::<OpticalDepth>();
}
