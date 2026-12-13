use qtty_core::{ConversionFactor, Length};

const NAMED: ConversionFactor = ConversionFactor::exact(1_609_344, 1_000);

macro_rules! prefixed {
    ($name:ident, $factor:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
        #[unit(crate = qtty_core, symbol = "x", dimension = qtty_core::Length, factor = $factor)]
        pub struct $name;
    };
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "a", dimension = qtty_core::Length, factor = exact(1_000))]
pub struct Integer;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "b", dimension = qtty_core::Length, factor = exact(254, 10_000))]
pub struct Rational;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "c", dimension = qtty_core::Length, factor = pow10(-9))]
pub struct Decimal;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "d", dimension = qtty_core::Length, factor = approximate(core::f64::consts::PI))]
pub struct Irrational;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "e", dimension = qtty_core::Length, factor = NAMED)]
pub struct Named;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "f", dimension = qtty_core::Length, factor = ConversionFactor::exact(1, 3).mul(ConversionFactor::exact(3, 1)))]
pub struct Composed;

prefixed!(ThroughMacro, pow10(3));

const _: Option<Length> = None;

fn main() {
    use qtty_core::Unit;
    assert_eq!(Integer::FACTOR, ConversionFactor::exact(1000, 1));
    assert_eq!(Rational::FACTOR, ConversionFactor::exact(127, 5000));
    assert_eq!(Decimal::FACTOR, ConversionFactor::pow10(-9));
    assert!(!Irrational::FACTOR.is_exact());
    assert_eq!(Named::FACTOR, NAMED);
    assert_eq!(Composed::FACTOR, ConversionFactor::unity());
    assert_eq!(ThroughMacro::FACTOR, ConversionFactor::pow10(3));
}
