use qtty_core::length::{Meter, Meters, Kilometers};
use qtty_core::Quantity;

fn main() {
    let distance = Meters::new(10.0);
    // Dimensionful factors must not compile.
    let _ = distance.scale_by(Kilometers::new(2.0));
    let _: Quantity<Meter> = distance;
}
