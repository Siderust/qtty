#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "bad", dimension = qtty_core::Length, factor = exact(-3, 2))]
pub struct Bad;

fn main() {}
