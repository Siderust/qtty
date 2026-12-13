use qtty_core::units::dimensionless::{Albedos, OpticalDepths};

fn main() {
    // Equal dimension, different scientific kind: not a ratio of like quantities.
    let _ = OpticalDepths::new(0.5).ratio_to(Albedos::new(0.3));
}
