use qtty_core::length::Meter;
use qtty_core::Quantity;

fn main() {
    let q = Quantity::<Meter, u32>::new(1);
    // Unsigned Exact scalars do not support checked negation.
    let _ = q.try_neg();
}
