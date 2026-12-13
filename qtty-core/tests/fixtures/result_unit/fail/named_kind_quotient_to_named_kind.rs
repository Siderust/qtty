use qtty_core::units::dimensionless::{Albedo, Albedos};

fn main() {
    // A quotient of named kinds is generic, so it does not silently become
    // another named kind.
    let q = Albedos::new(0.5) / Albedos::new(0.25);
    let _: qtty_core::Quantity<Albedo> = q;
}
