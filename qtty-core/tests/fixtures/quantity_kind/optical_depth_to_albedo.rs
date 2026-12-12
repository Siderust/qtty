use qtty_core::units::dimensionless::{Albedo, OpticalDepths};

fn main() {
    let depth = OpticalDepths::new(0.7);
    // Scientifically incompatible: must not compile.
    let _ = depth.to::<Albedo>();
}
