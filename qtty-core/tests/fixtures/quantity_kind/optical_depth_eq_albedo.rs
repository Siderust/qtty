use qtty_core::units::dimensionless::{Albedos, OpticalDepths};

fn main() {
    let depth = OpticalDepths::new(0.7);
    let albedo = Albedos::new(0.7);
    // Cross-kind equality helpers must not compile.
    let _ = depth.eq_unit(&albedo);
}
