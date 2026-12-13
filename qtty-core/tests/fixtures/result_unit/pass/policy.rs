use qtty_core::length::{Kilometer, Kilometers, Meter, Meters};
use qtty_core::time::{Hour, Hours, Second, Seconds};
use qtty_core::units::dimensionless::{Albedo, Albedos, Ratio, Ratios};
use qtty_core::{Per, Prod, Quantity};

fn main() {
    // Like quantities divide into the canonical ratio, whatever their units,
    // and the stored scalar type is kept.
    let _: Quantity<Ratio> = Meters::new(1.0) / Meters::new(2.0);
    let _: Quantity<Ratio> = Meters::new(1.0) / Kilometers::new(2.0);
    let _: Quantity<Ratio> = Seconds::new(1.0) / Hours::new(2.0);
    let _: Quantity<Ratio, f32> = Quantity::<Meter, f32>::new(1.0) / Quantity::<Meter, f32>::new(2.0);
    let _: Quantity<Ratio, i32> = Quantity::<Kilometer, i32>::new(1) / Quantity::<Meter, i32>::new(500);

    // Unlike quantities keep a structural unit.
    let v: Quantity<Per<Meter, Second>> = Meters::new(1.0) / Seconds::new(2.0);
    let _: Quantity<Per<Kilometer, Hour>> = Kilometers::new(1.0) / Hours::new(2.0);
    let _: Quantity<Prod<Meter, Meter>> = Meters::new(1.0) * Meters::new(2.0);
    let _: Quantity<Prod<Meter, Second>> = Meters::new(1.0) * Seconds::new(2.0);

    // Cancellation.
    let _: Quantity<Meter> = v * Seconds::new(2.0);
    let _: Quantity<Meter> = Seconds::new(2.0) * v;
    let _: Quantity<Second> = Meters::new(1.0) / v;
    let _: Quantity<Ratio> = v / v;

    // A ratio scales without changing the unit; ratio arithmetic is closed.
    let _: Quantity<Meter> = Meters::new(1.0) * Ratios::new(2.0);
    let _: Quantity<Meter> = Ratios::new(2.0) * Meters::new(1.0);
    let _: Quantity<Meter> = Meters::new(1.0) / Ratios::new(2.0);
    let _: Quantity<Ratio> = Ratios::new(1.0) * Ratios::new(2.0);
    let _: Quantity<Ratio> = Ratios::new(1.0) / Ratios::new(2.0);

    // Named kinds survive scaling; their own quotients are generic.
    let _: Quantity<Albedo> = Albedos::new(0.5) / Ratios::new(2.0);
    let _: Quantity<Ratio> = Albedos::new(0.5) / Albedos::new(0.25);
}
