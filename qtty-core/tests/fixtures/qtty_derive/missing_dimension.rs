#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "bad", factor = exact(1))]
pub struct MissingDimension;

fn main() {}
