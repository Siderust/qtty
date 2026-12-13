use qtty_core::length::{Kilometer, Kilometers, Meter, Meters};
use qtty_core::time::{Second, Seconds};
use qtty_core::units::dimensionless::{Ratio, Ratios};
use qtty_core::{Per, Prod, Quantity};

fn main() {
    // Same-unit and mixed-unit division are both structural quotients that keep
    // the stored scalar type.
    let _: Quantity<Per<Meter, Meter>> = Meters::new(1.0) / Meters::new(2.0);
    let _: Quantity<Per<Meter, Kilometer>> = Meters::new(1.0) / Kilometers::new(2.0);
    let _: Quantity<Per<Meter, Meter>, f32> =
        Quantity::<Meter, f32>::new(1.0) / Quantity::<Meter, f32>::new(2.0);
    let _: Quantity<Per<Meter, Meter>, i32> =
        Quantity::<Meter, i32>::new(4) / Quantity::<Meter, i32>::new(2);

    // Canonical typed ratio on demand.
    let _: Ratios = (Meters::new(1.0) / Kilometers::new(2.0)).to::<Ratio>();
    let _: Ratios = Meters::new(1.0).ratio_to(Kilometers::new(2.0));

    // Derived dimensions and structural cancellation.
    let v: Quantity<Per<Meter, Second>> = Meters::new(1.0) / Seconds::new(2.0);
    let _: Quantity<Meter> = v * Seconds::new(2.0);
    let _: Quantity<Second> = Meters::new(1.0) / v;
    let _: Quantity<Prod<Meter, Second>> = Meters::new(1.0) * Seconds::new(2.0);
}
