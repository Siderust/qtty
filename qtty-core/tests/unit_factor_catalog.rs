// SPDX-License-Identifier: BSD-3-Clause
// Copyright (C) 2026 Vallés Puig, Ramon

//! Scientific classification of the built-in unit catalog.
//!
//! Exactness is a declaration of the unit's definition. This file checks, family
//! by family and against independent definitions (SI brochure, BIPM, IAU
//! resolutions, international yard and pound agreement, NIST SP 811, CODATA),
//! that every unit is classified correctly, and audits the source so that no
//! declaration can silently change class.

#![cfg(feature = "all-units")]

use qtty_core::{ConversionFactor, Unit, UnitRatio};

/// Exact rational reference (`ConversionFactor::exact` reduces to lowest terms).
fn ex(n: i128, d: i128) -> ConversionFactor {
    ConversionFactor::exact(n, d)
}

const E9: i128 = 1_000_000_000;

macro_rules! assert_exact {
    ($($unit:ty => $factor:expr),+ $(,)?) => {$(
        assert_eq!(
            <$unit as Unit>::FACTOR,
            $factor,
            "{}",
            stringify!($unit)
        );
        assert!(<$unit as Unit>::FACTOR.is_exact(), "{} must be exact", stringify!($unit));
    )+};
}

macro_rules! assert_approximate {
    ($($unit:ty => $value:expr),+ $(,)?) => {$(
        let factor = <$unit as Unit>::FACTOR;
        assert!(!factor.is_exact(), "{} must be approximate", stringify!($unit));
        assert!(factor.is_valid(), "{}", stringify!($unit));
        let reference: f64 = $value;
        let got = <$unit as UnitRatio>::RATIO;
        assert!(
            ((got - reference) / reference).abs() < 1e-14,
            "{}: {got:e} vs {reference:e}",
            stringify!($unit)
        );
    )+};
}

// ─────────────────────────────────────────────────────────────────────────────
// Length
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn length_si_and_customary_units_are_exact() {
    use qtty_core::length::*;
    assert_exact! {
        Meter => ex(1, 1),
        Kilometer => ex(1_000, 1),
        Millimeter => ex(1, 1_000),
        Centimeter => ex(1, 100),
        Micrometer => ex(1, 1_000_000),
        Nanometer => ex(1, E9),
        Yoctometer => ex(1, 10i128.pow(24)),
        Yottameter => ex(10i128.pow(24), 1),
        // International yard and pound agreement (1959).
        Inch => ex(254, 10_000),
        Foot => ex(3_048, 10_000),
        Yard => ex(9_144, 10_000),
        Mile => ex(1_609_344, 1_000),
        // Nautical mile: 1852 m by international agreement (1929).
        NauticalMile => ex(1_852, 1),
        // Survey units are defined from the international foot.
        Chain => ex(66 * 3_048, 10_000),
        Rod => ex(165 * 3_048, 100_000),
        Link => ex(66 * 3_048, 1_000_000),
        Fathom => ex(6 * 3_048, 10_000),
    }
}

#[test]
fn length_astronomical_exact_definitions() {
    use qtty_core::length::nominal::*;
    use qtty_core::length::*;
    assert_exact! {
        // IAU 2012 Resolution B2.
        AstronomicalUnit => ex(149_597_870_700, 1),
        // c * 365.25 d = 299_792_458 m/s * 31_557_600 s.
        LightYear => ex(299_792_458 * 31_557_600, 1),
        // IAU 2015 Resolution B3 nominal values.
        SolarRadius => ex(695_700_000, 1),
        JupiterRadius => ex(71_492_000, 1),
        SolarDiameter => ex(2 * 695_700_000, 1),
        // WGS-84 defining constant.
        EarthEquatorialRadius => ex(6_378_137, 1),
    }
}

#[test]
fn parsec_is_not_an_exact_rational() {
    use qtty_core::length::*;
    // pc = au * 648000 / pi: the definition is exact but irrational.
    assert_approximate! {
        Parsec => 3.085_677_581_491_367e16,
        Kiloparsec => 3.085_677_581_491_367e19,
        Megaparsec => 3.085_677_581_491_367e22,
        Gigaparsec => 3.085_677_581_491_367e25,
    }
}

#[test]
fn measured_and_conventional_lengths_are_approximate() {
    use qtty_core::length::nominal::*;
    use qtty_core::length::*;
    assert_approximate! {
        // CODATA 2022 values.
        BohrRadius => 5.291_772_105_44e-11,
        ClassicalElectronRadius => 2.817_940_320_5e-15,
        PlanckLength => 1.616_255e-35,
        ElectronReducedComptonWavelength => 3.861_592_674_4e-13,
        // Mean / measured quantities.
        EarthRadius => 6_371_000.0,
        EarthPolarRadius => 6_356_752.314_2,
        LunarRadius => 1_737_400.0,
        LunarDistance => 384_400_000.0,
        EarthMeridionalCircumference => 40_007_863.0,
        EarthEquatorialCircumference => 40_075_017.0,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Time, angle
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn time_units_with_exact_definitions() {
    use qtty_core::time::*;
    assert_exact! {
        Second => ex(1, 1),
        Millisecond => ex(1, 1_000),
        Attosecond => ex(1, 10i128.pow(18)),
        Terasecond => ex(10i128.pow(12), 1),
        Minute => ex(60, 1),
        Hour => ex(3_600, 1),
        Day => ex(86_400, 1),
        Week => ex(7 * 86_400, 1),
        Fortnight => ex(14 * 86_400, 1),
        // Gregorian mean year: 365.2425 d.
        Year => ex(3_652_425 * 86_400, 10_000),
        Decade => ex(10 * 3_652_425 * 86_400, 10_000),
        Century => ex(100 * 3_652_425 * 86_400, 10_000),
        Millennium => ex(1_000 * 3_652_425 * 86_400, 10_000),
        // Julian conventions (IAU): 365.25 d and 36525 d.
        JulianYear => ex(36_525 * 864, 1),
        JulianCentury => ex(36_525 * 86_400, 1),
    }
}

#[test]
fn astronomical_time_units_are_approximate() {
    use qtty_core::time::*;
    assert_approximate! {
        SiderealDay => 86_164.090_5,
        SynodicMonth => 29.530_590 * 86_400.0,
        SiderealYear => 365.256_363_004 * 86_400.0,
    }
}

#[test]
fn angular_units_exact_versus_irrational() {
    use qtty_core::angular::*;
    assert_exact! {
        Degree => ex(1, 1),
        Arcminute => ex(1, 60),
        Arcsecond => ex(1, 3_600),
        MilliArcsecond => ex(1, 3_600_000),
        MicroArcsecond => ex(1, 3_600_000_000),
        Turn => ex(360, 1),
        HourAngle => ex(15, 1),
        Gradian => ex(9, 10),
    }
    // 180 / pi degrees per radian: irrational.
    assert_approximate! {
        Radian => 57.295_779_513_082_32,
        Milliradian => 0.057_295_779_513_082_32,
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Mass, force, energy, power, pressure, thermodynamics
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn mass_units() {
    use qtty_core::mass::*;
    assert_exact! {
        Gram => ex(1, 1_000),
        Kilogram => ex(1, 1),
        Milligram => ex(1, 1_000_000),
        Yottagram => ex(10i128.pow(21), 1),
        Tonne => ex(1_000, 1),
        Carat => ex(1, 5_000),
        // International pound: 0.45359237 kg.
        Pound => ex(45_359_237, 100_000_000),
        Ounce => ex(45_359_237, 1_600_000_000),
        Stone => ex(14 * 45_359_237, 100_000_000),
        ShortTon => ex(2_000 * 45_359_237, 100_000_000),
        LongTon => ex(2_240 * 45_359_237, 100_000_000),
        // Troy/avoirdupois grain: 64.79891 mg.
        Grain => ex(6_479_891, 100_000_000_000),
    }
    assert_approximate! {
        // CODATA 2022 atomic mass constant and the solar mass scale, in kg.
        AtomicMassUnit => 1.660_539_068_92e-27,
        SolarMass => 1.988_416e30,
    }
}

#[test]
fn energy_units() {
    use qtty_core::energy::*;
    assert_exact! {
        Joule => ex(1, 1),
        Kilojoule => ex(1_000, 1),
        Nanojoule => ex(1, E9),
        WattHour => ex(3_600, 1),
        KilowattHour => ex(3_600_000, 1),
        Erg => ex(1, 10_000_000),
        // SI 2019: e = 1.602176634e-19 C, so 1 eV is exact.
        Electronvolt => ex(1_602_176_634, 10i128.pow(28)),
        Kiloelectronvolt => ex(1_602_176_634, 10i128.pow(25)),
        Megaelectronvolt => ex(1_602_176_634, 10i128.pow(22)),
        // Thermochemical calorie: 4.184 J.
        Calorie => ex(4_184, 1_000),
        Kilocalorie => ex(4_184, 1),
        // International Table BTU: 1055.05585262 J.
        BritishThermalUnit => ex(105_505_585_262, 100_000_000),
        Therm => ex(105_505_585_262, 1_000),
    }
}

#[test]
fn force_power_pressure_temperature_units() {
    use qtty_core::force::*;
    use qtty_core::power::*;
    use qtty_core::pressure::*;
    use qtty_core::temperature::*;
    assert_exact! {
        Newton => ex(1, 1),
        Kilonewton => ex(1_000, 1),
        Dyne => ex(1, 100_000),
        // lbf = 0.45359237 kg * 9.80665 m/s^2.
        PoundForce => ex(44_482_216_152_605, 10_000_000_000_000),
        Watt => ex(1, 1),
        Milliwatt => ex(1, 1_000),
        Yoctowatt => ex(1, 10i128.pow(24)),
        ErgPerSecond => ex(1, 10_000_000),
        HorsepowerMetric => ex(73_549_875, 100_000),
        HorsepowerElectric => ex(746, 1),
        // IAU 2015 B3 nominal solar luminosity: 3.828e26 W.
        SolarLuminosity => ex(3_828 * 10i128.pow(23), 1),
        Pascal => ex(1, 1),
        Hectopascal => ex(100, 1),
        Bar => ex(100_000, 1),
        Atmosphere => ex(101_325, 1),
        Torr => ex(101_325, 760),
        Kelvin => ex(1, 1),
        Rankine => ex(5, 9),
    }
    // Rounded decimals of derived quantities, not definitions.
    assert_approximate! {
        MillimeterOfMercury => 101_325.0 / 760.0,
        PoundPerSquareInch => 6_894.757_293,
        InchOfMercury => 3_386.389,
    }
}

#[test]
fn si_prefix_macros_define_exact_decades() {
    use qtty_core::energy::*;
    use qtty_core::force::*;
    use qtty_core::frequency::*;
    use qtty_core::mass::*;
    use qtty_core::power::*;
    use qtty_core::pressure::*;
    assert_exact! {
        Terajoule => ex(10i128.pow(12), 1),
        Picojoule => ex(1, 10i128.pow(12)),
        Giganewton => ex(E9, 1),
        Kilohertz => ex(1_000, 1),
        Millihertz => ex(1, 1_000),
        Megapascal => ex(1_000_000, 1),
        Yottawatt => ex(10i128.pow(24), 1),
        Zeptogram => ex(1, 10i128.pow(24)),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Area, volume, acceleration, density, electrical, photometry, radiometry
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn area_and_volume_units() {
    use qtty_core::area::*;
    use qtty_core::volume::*;
    assert_exact! {
        SquareInch => ex(64_516, 100_000_000),
        SquareFoot => ex(9_290_304, 100_000_000),
        SquareYard => ex(83_612_736, 100_000_000),
        SquareMile => ex(2_589_988_110_336, 1_000_000),
        Hectare => ex(10_000, 1),
        Are => ex(100, 1),
        // International acre: 4046.8564224 m^2.
        Acre => ex(40_468_564_224, 10_000_000),
        CubicInch => ex(16_387_064, 10i128.pow(12)),
        CubicFoot => ex(28_316_846_592, 10i128.pow(12)),
        // US liquid gallon: exactly 231 cubic inches = 3.785411784 L.
        UsGallon => ex(3_785_411_784, 10i128.pow(12)),
        UsFluidOunce => ex(295_735_295_625, 10i128.pow(16)),
        Liter => ex(1, 1_000),
        Milliliter => ex(1, 1_000_000),
        CubicKilometer => ex(10i128.pow(9), 1),
    }
}

#[test]
fn acceleration_density_and_electrical_units() {
    use qtty_core::acceleration::*;
    use qtty_core::density::*;
    use qtty_core::electrical::*;
    assert_exact! {
        // Standard gravity: 9.80665 m/s^2 by definition (CGPM 1901).
        StandardGravity => ex(980_665, 100_000),
        KilogramPerCubicMeter => ex(1, 1),
        GramPerCubicCentimeter => ex(1_000, 1),
        Ampere => ex(1, 1),
        Milliampere => ex(1, 1_000),
        Kilovolt => ex(1_000, 1),
        Megaohm => ex(1_000_000, 1),
        Picofarad => ex(1, 10i128.pow(12)),
        Millitesla => ex(1, 1_000),
    }
    // lb/ft^3 is a rounded decimal of a derived quantity.
    assert_approximate! { PoundPerCubicFoot => 16.018_463_373 }
}

#[test]
fn photometric_and_radiometric_units() {
    use qtty_core::photometry::*;
    use qtty_core::radiometry::*;
    assert_exact! {
        Candela => ex(1, 1),
        Kilolumen => ex(1_000, 1),
        Millilux => ex(1, 1_000),
        WattPerSquareMeterSteradianNanometer => ex(E9, 1),
        ErgPerSecondSquareCentimeterSteradianAngstrom => ex(10_000_000, 1),
        PhotonPerSquareCentimeterNanosecondSteradianNanometer => ex(10i128.pow(22), 1),
    }
}

#[test]
fn dimensionless_markers_are_unity() {
    use qtty_core::units::dimensionless::*;
    assert_exact! {
        Ratio => ex(1, 1),
        OpticalDepth => ex(1, 1),
        Airmass => ex(1, 1),
        Transmittance => ex(1, 1),
        Albedo => ex(1, 1),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Exactness is a declaration, not an inference
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "wholeish", dimension = qtty_core::Length, factor = approximate(1000.0))]
struct WholeNumberButApproximate;

#[derive(Clone, Copy, Debug, PartialEq, qtty_derive::Unit)]
#[unit(crate = qtty_core, symbol = "third", dimension = qtty_core::Length, factor = exact(1, 3))]
struct ExactThird;

#[test]
fn a_round_number_can_be_declared_approximate_and_a_fraction_exact() {
    assert!(!<WholeNumberButApproximate as Unit>::FACTOR.is_exact());
    assert_eq!(<WholeNumberButApproximate as UnitRatio>::RATIO, 1000.0);
    assert!(<ExactThird as Unit>::FACTOR.is_exact());
    assert_eq!(<ExactThird as UnitRatio>::RATIO, 1.0 / 3.0);
    // Exactness changes what integer conversion accepts, not floating point.
    use qtty_core::length::Meter;
    use qtty_core::{ConversionError, Quantity};
    assert_eq!(
        Quantity::<WholeNumberButApproximate, i64>::new(1)
            .try_to::<Meter>()
            .unwrap_err(),
        ConversionError::PrecisionLoss
    );
    assert_eq!(
        Quantity::<ExactThird, i64>::new(3)
            .try_to::<Meter>()
            .unwrap()
            .value(),
        1
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Source audit
// ─────────────────────────────────────────────────────────────────────────────

fn rust_sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every `#[unit(...)]` declaration in the catalog uses the explicit factor DSL,
/// and the set of approximate declarations is exactly the audited list.
#[test]
fn catalog_declarations_are_explicit_and_the_approximate_set_is_frozen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/units");
    let mut files = Vec::new();
    rust_sources(&root, &mut files);
    files.sort();

    let mut approximate = Vec::new();
    let mut declarations = 0;
    for file in files {
        let source = std::fs::read_to_string(&file).unwrap();
        let name = file
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let mut lines = source.lines().peekable();
        while let Some(line) = lines.next() {
            let trimmed = line.trim_start();
            if !trimmed.starts_with("#[unit(") {
                continue;
            }
            declarations += 1;
            assert!(
                !trimmed.contains("ratio ="),
                "{name}: legacy `ratio` attribute: {trimmed}"
            );
            let factor = trimmed
                .split("factor = ")
                .nth(1)
                .unwrap_or_else(|| panic!("{name}: missing `factor =`: {trimmed}"));
            let allowed = ["exact(", "pow10(", "approximate(", "$factor"];
            assert!(
                allowed.iter().any(|p| factor.starts_with(p)),
                "{name}: factor must be exact(..), pow10(..), approximate(..): {trimmed}"
            );
            if factor.starts_with("approximate(") {
                // The declared struct follows (possibly after other attributes).
                let mut ident = None;
                for next in lines.by_ref() {
                    if let Some(rest) = next.trim_start().strip_prefix("pub struct ") {
                        ident = Some(rest.trim_end_matches(';').trim().to_string());
                        break;
                    }
                }
                approximate.push(format!("{name}:{}", ident.unwrap()));
            }
        }
    }
    assert!(
        declarations > 200,
        "audit must see the whole catalog ({declarations})"
    );

    let expected = [
        "angular/mod.rs:Milliradian",
        "angular/mod.rs:Radian",
        "density.rs:PoundPerCubicFoot",
        "length/astro.rs:EarthPolarRadius",
        "length/astro.rs:EarthRadius",
        "length/astro.rs:Gigaparsec",
        "length/astro.rs:Kiloparsec",
        "length/astro.rs:LunarDistance",
        "length/astro.rs:LunarRadius",
        "length/astro.rs:Megaparsec",
        "length/astro.rs:Parsec",
        "length/fundamental_physics.rs:BohrRadius",
        "length/fundamental_physics.rs:ClassicalElectronRadius",
        "length/fundamental_physics.rs:ElectronReducedComptonWavelength",
        "length/fundamental_physics.rs:PlanckLength",
        "length/navigation.rs:EarthEquatorialCircumference",
        "length/navigation.rs:EarthMeridionalCircumference",
        "mass/astro.rs:SolarMass",
        "mass/fundamental_physics.rs:AtomicMassUnit",
        "pressure.rs:InchOfMercury",
        "pressure.rs:MillimeterOfMercury",
        "pressure.rs:PoundPerSquareInch",
        "time/astro.rs:SiderealDay",
        "time/astro.rs:SiderealYear",
        "time/astro.rs:SynodicMonth",
    ];
    approximate.sort();
    assert_eq!(
        approximate, expected,
        "approximate declarations changed: review the classification"
    );
}
