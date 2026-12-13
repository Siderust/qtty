use qtty_core::length::{Meter, Meters};
use qtty_core::time::Seconds;

fn main() {
    // A structural quotient is a velocity, not a length.
    let v = Meters::new(1.0) / Seconds::new(2.0);
    let _ = v.to::<Meter>();
}
