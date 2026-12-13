use qtty_core::length::Meters;
use qtty_core::time::Seconds;

fn main() {
    let _ = Meters::new(1.0).ratio_to(Seconds::new(1.0));
}
