use qtty_core::units::dimensionless::{OpticalDepth, Ratios};

fn main() {
    let ratio = Ratios::new(0.5);
    // Generic ratios are not ordinary-convertible to optical depth.
    let _ = ratio.to::<OpticalDepth>();
}
