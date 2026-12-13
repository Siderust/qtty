#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "bad", dimension = qtty_core::Length, factor = approximate(-2.0))]
pub struct Bad;

fn main() {}
