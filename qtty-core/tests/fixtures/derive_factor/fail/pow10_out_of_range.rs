#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "bad", dimension = qtty_core::Length, factor = pow10(39))]
pub struct Bad;

fn main() {}
