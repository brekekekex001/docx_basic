/// A measurement in twentieths of a point
///
/// This is the standard WordprocessingML unit for page sizes, margins,
/// paragraph spacing, indentation, and tab stops.
///
/// One inch is 1440 twips. One point is 20 twips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Twips(pub u32);

impl Twips {
    /// Creates a raw twip value
    ///
    /// This is useful when the caller already knows the exact WordprocessingML
    /// value to emit.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw twip value
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A measurement in half-points
///
/// This is the standard WordprocessingML unit for font sizes.
///
/// For example, `HalfPoints(24)` means 12pt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HalfPoints(pub u32);

impl HalfPoints {
    /// Creates a raw half-point value
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns the raw half-point value
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A measurement in millimetres
///
/// Converting millimetres to twips rounds to the nearest twip.
///
/// `NaN`, infinity, and values outside the range of `u32` twips may panic
/// during conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mm(pub f64);

/// A measurement in inches
///
/// Converting inches to twips rounds to the nearest twip.
///
/// `NaN`, infinity, and values outside the range of `u32` twips may panic
/// during conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inches(pub f64);

/// A measurement in points
///
/// Points can be converted to twips for paragraph layout, or to half-points
/// for font sizes.
///
/// `NaN`, infinity, and values outside the target range may panic during
/// conversion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Points(pub f64);

fn finite_non_negative(value: f64, unit: &'static str) -> f64 {
    assert!(value.is_finite(), "{unit} value must be finite");
    assert!(value >= 0.0, "{unit} value must not be negative");
    value
}

fn rounded_u32(value: f64, unit: &'static str) -> u32 {
    let value = finite_non_negative(value, unit).round();

    assert!(
        value <= f64::from(u32::MAX),
        "{unit} value is too large for u32"
    );

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let converted = value as u32;

    converted
}

/// Convert `Mm` to `Twips`
///
/// # Panics
/// Panics if invalid values are encountered. These values are:
/// * `f64::INFINITY`
/// * `f64::NAN`
/// * negative numbers
/// * a number that, when converted to `Twips`, exceeds the bounds of `u32`
impl From<Mm> for Twips {
    fn from(value: Mm) -> Self {
        Twips(rounded_u32(value.0 * 1440.0 / 25.4, "millimetre"))
    }
}

/// Convert `Inches` to `Twips`
///
/// # Panics
/// Panics if invalid values are encountered. These values are:
/// * `f64::INFINITY`
/// * `f64::NAN`
/// * negative numbers
/// * a number that, when converted to `Twips`, exceeds the bounds of `u32`
impl From<Inches> for Twips {
    fn from(value: Inches) -> Self {
        Twips(rounded_u32(value.0 * 1440.0, "inch"))
    }
}

/// Convert `Points` to `Twips`
///
/// # Panics
/// Panics if invalid values are encountered. These values are:
/// * `f64::INFINITY`
/// * `f64::NAN`
/// * negative numbers
/// * a number that, when converted to `Twips`, exceeds the bounds of `u32`
impl From<Points> for Twips {
    fn from(value: Points) -> Self {
        Twips(rounded_u32(value.0 * 20.0, "point"))
    }
}

/// Convert `Points` to `HalfPoints`
///
/// # Panics
/// Panics if invalid values are encountered. These values are:
/// * `f64::INFINITY`
/// * `f64::NAN`
/// * negative numbers
/// * a number that, when converted to `HalfPoints`, exceeds the bounds of `u32`
impl From<Points> for HalfPoints {
    fn from(value: Points) -> Self {
        HalfPoints(rounded_u32(value.0 * 2.0, "point"))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn converts_inches_to_twips() {
        assert_eq!(Twips::from(Inches(1.0)).get(), 1440);
    }

    #[test]
    fn converts_mm_to_twips() {
        assert_eq!(Twips::from(Mm(10.0)).get(), 567);
    }

    #[test]
    fn converts_points_to_twips() {
        assert_eq!(Twips::from(Points(12.0)).get(), 240);
    }

    #[test]
    fn converts_points_to_half_points() {
        assert_eq!(HalfPoints::from(Points(12.0)).get(), 24);
    }

    #[test]
    fn converts_mm_to_twips_rounded() {
        assert_eq!(Twips::from(Mm(10.0)).get(), 567);
    }

    #[test]
    #[should_panic(expected = "millimetre value must be finite")]
    fn nan_mm_to_twips_panics() {
        let _ = Twips::from(Mm(f64::NAN));
    }

    #[test]
    #[should_panic(expected = "millimetre value must be finite")]
    fn infinite_mm_to_twips_panics() {
        let _ = Twips::from(Mm(f64::INFINITY));
    }

    #[test]
    #[should_panic(expected = "millimetre value is too large for u32")]
    fn large_mm_to_twips_panics() {
        let _ = Twips::from(Mm(f64::from(u32::MAX)));
    }

    #[test]
    #[should_panic(expected = "inch value must not be negative")]
    fn negative_inches_to_twips_panics() {
        let _ = Twips::from(Inches(-1.0));
    }
}
