use crate::{
    DecimalError, ErrorKind,
    integer::{MAX_WIRE_SCALE, Small, pow10, precision, small_pow10},
};
use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};
use std::{
    cmp::Ordering,
    fmt,
    str::FromStr,
    sync::{LazyLock, OnceLock},
};

static ZERO_INTEGER: LazyLock<BigInt> = LazyLock::new(BigInt::zero);

#[derive(Default)]
enum Coefficient {
    #[default]
    Uninitialized,
    Inline {
        // Store the words at u64 alignment to keep Decimal compact.
        words: [u64; 2],
        negative: bool,
        borrowed: OnceLock<Box<BigInt>>,
    },
    Big(BigInt),
}

impl Coefficient {
    fn inline(value: Small) -> Self {
        Self::Inline {
            words: [value.magnitude as u64, (value.magnitude >> 64) as u64],
            negative: value.negative,
            borrowed: OnceLock::new(),
        }
    }

    fn small(words: [u64; 2], negative: bool) -> Small {
        Small {
            magnitude: u128::from(words[0]) | (u128::from(words[1]) << 64),
            negative,
        }
    }

    fn as_big(&self) -> &BigInt {
        match self {
            Self::Uninitialized => &ZERO_INTEGER,
            Self::Inline {
                words,
                negative,
                borrowed,
            } => {
                if *words == [0, 0] {
                    &ZERO_INTEGER
                } else {
                    borrowed.get_or_init(|| Box::new(Self::small(*words, *negative).to_big()))
                }
            }
            Self::Big(value) => value,
        }
    }
}

impl Clone for Coefficient {
    fn clone(&self) -> Self {
        match self {
            Self::Uninitialized => Self::Uninitialized,
            Self::Inline {
                words, negative, ..
            } => Self::inline(Self::small(*words, *negative)),
            Self::Big(value) => Self::Big(value.clone()),
        }
    }
}

impl fmt::Debug for Coefficient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Uninitialized => Option::<BigInt>::None.fmt(f),
            Self::Inline {
                words, negative, ..
            } => Some(Self::small(*words, *negative).to_big()).fmt(f),
            Self::Big(value) => Some(value).fmt(f),
        }
    }
}

/// Arbitrary-size coefficient times 10 to the negative scale.
/// Default is an uninitialized numerical zero; constructors initialize it.
#[derive(Clone, Debug, Default)]
pub struct Decimal {
    coefficient: Coefficient,
    pub(crate) scale: usize,
}

/// Valid alone determines nullness; invalid values may retain an inner value.
#[derive(Clone, Debug, Default)]
pub struct NullDecimal {
    /// Stored value; it may remain populated when `valid` is false.
    pub decimal: Decimal,
    /// Whether this value is present. This flag alone controls nullness.
    pub valid: bool,
}
impl NullDecimal {
    /// Wraps a decimal as valid, including an uninitialized numerical zero.
    pub fn new(decimal: Decimal) -> Self {
        Self {
            decimal,
            valid: true,
        }
    }
}

impl Decimal {
    pub(crate) fn from_parts(coefficient: BigInt, scale: usize) -> Self {
        if let Some(magnitude) = coefficient.magnitude().to_u128() {
            Self::from_small(Small::new(magnitude, coefficient.is_negative()), scale)
        } else {
            Self::from_owned_parts(coefficient, scale)
        }
    }
    // Keep caller-owned BigInt storage available to into_coefficient unchanged.
    pub(crate) fn from_owned_parts(coefficient: BigInt, scale: usize) -> Self {
        Self::from_storage(Coefficient::Big(coefficient), scale)
    }
    pub(crate) fn from_small(value: Small, scale: usize) -> Self {
        Self::from_storage(Coefficient::inline(value), scale)
    }
    fn from_storage(coefficient: Coefficient, scale: usize) -> Self {
        // Public boundaries validate scale; arithmetic preserves this invariant.
        assert!(
            scale <= isize::MAX as usize,
            "invalid internal decimal scale"
        );
        Self { coefficient, scale }
    }
    pub(crate) fn small(&self) -> Option<Small> {
        match &self.coefficient {
            Coefficient::Uninitialized => Some(Small::new(0, false)),
            Coefficient::Inline {
                words, negative, ..
            } => Some(Coefficient::small(*words, *negative)),
            Coefficient::Big(_) => None,
        }
    }
    pub(crate) fn raw(&self) -> &BigInt {
        self.coefficient.as_big()
    }
    pub(crate) fn take_coefficient(self) -> BigInt {
        match self.coefficient {
            Coefficient::Uninitialized => BigInt::ZERO,
            Coefficient::Inline {
                words,
                negative,
                borrowed,
            } => borrowed.into_inner().map_or_else(
                || Coefficient::small(words, negative).to_big(),
                |value| *value,
            ),
            Coefficient::Big(value) => value,
        }
    }
    /// Creates an initialized integer with scale zero.
    pub fn new(value: i64) -> Self {
        Self::from_small(Small::signed(i128::from(value)), 0)
    }
    /// Creates an initialized native-width integer with scale zero.
    pub fn new_from_int(value: isize) -> Self {
        Self::from_small(Small::signed(value as i128), 0)
    }
    /// Clones the value, including its scale and initialization state.
    pub fn new_from_decimal(value: &Self) -> Self {
        value.clone()
    }
    /// Creates `value * 10^-prec`; `prec` counts decimal places.
    ///
    /// # Errors
    /// Returns `InvalidPrecision` when `prec` is negative.
    pub fn new_with_prec(value: i64, prec: isize) -> Result<Self, DecimalError> {
        Ok(Self::from_small(
            Small::signed(i128::from(value)),
            precision(prec)?,
        ))
    }
    /// Creates a signed coefficient at `prec` decimal places. See [`Self::new_with_prec`].
    pub fn new_from_int64(value: i64, prec: isize) -> Result<Self, DecimalError> {
        Self::new_with_prec(value, prec)
    }
    /// Creates an unsigned coefficient at `prec` decimal places.
    ///
    /// # Errors
    /// Returns `InvalidPrecision` when `prec` is negative.
    pub fn new_from_uint64(value: u64, prec: isize) -> Result<Self, DecimalError> {
        Ok(Self::from_small(
            Small::new(u128::from(value), false),
            precision(prec)?,
        ))
    }
    /// Copies an arbitrary-size integer with scale zero.
    /// Use [`Self::try_from_coefficient`] to transfer ownership instead.
    pub fn new_from_big_int(value: &BigInt) -> Self {
        Self::from_parts(value.clone(), 0)
    }
    /// Copies a coefficient at `prec` decimal places.
    /// Use [`Self::try_from_coefficient`] to transfer ownership instead.
    ///
    /// # Errors
    /// Returns `InvalidPrecision` when `prec` is negative.
    pub fn new_from_big_int_with_prec(value: &BigInt, prec: isize) -> Result<Self, DecimalError> {
        Ok(Self::from_parts(value.clone(), precision(prec)?))
    }
    /// Preserves the integer value while appending `prec` decimal places.
    /// For example, `(12, 2)` represents `12.00`, unlike [`Self::new_with_prec`].
    ///
    /// # Errors
    /// Returns `InvalidPrecision` when `prec` is negative.
    pub fn new_with_append_prec(value: i64, prec: isize) -> Result<Self, DecimalError> {
        let p = precision(prec)?;
        if let Some(coefficient) = Small::signed(i128::from(value)).scale_up(p) {
            return Ok(Self::from_small(coefficient, p));
        }
        Ok(Self::from_parts(BigInt::from(value) * pow10(p), p))
    }
    /// Preserves the unsigned integer value while appending decimal places.
    ///
    /// # Errors
    /// Returns `InvalidPrecision` when `prec` is negative.
    pub fn new_from_uint_with_append_prec(value: u64, prec: isize) -> Result<Self, DecimalError> {
        let p = precision(prec)?;
        if let Some(coefficient) = Small::new(u128::from(value), false).scale_up(p) {
            return Ok(Self::from_small(coefficient, p));
        }
        Ok(Self::from_parts(BigInt::from(value) * pow10(p), p))
    }
    /// Parses trimmed decimal text with an optional sign and exponent.
    /// Both sides of a decimal point must contain digits; zero normalizes to scale zero.
    ///
    /// # Errors
    /// Returns `InvalidFormat` for invalid syntax or a scale magnitude above 131072.
    pub fn new_from_string(text: &str) -> Result<Self, DecimalError> {
        text.parse()
    }
    /// Parses decimal text, panicking on failure. Prefer [`Self::new_from_string`] for external input.
    ///
    /// # Panics
    /// Panics with the parsing [`DecimalError`] on invalid input.
    pub fn must_from_string(text: &str) -> Self {
        text.parse()
            .unwrap_or_else(|e: DecimalError| std::panic::panic_any(e))
    }
    /// Returns an independent copy of the unscaled integer coefficient.
    /// Use [`Self::coefficient`] to borrow or [`Self::into_coefficient`] to move it.
    pub fn big_int(&self) -> BigInt {
        self.small()
            .map_or_else(|| self.raw().clone(), Small::to_big)
    }
    /// Decimal places, not significant digits.
    pub fn precision(&self) -> isize {
        self.scale as isize
    }
    /// Reports whether this is the uninitialized zero produced by [`Default`].
    pub fn is_nil(&self) -> bool {
        matches!(self.coefficient, Coefficient::Uninitialized)
    }
    /// Returns -1, 0, or 1; uninitialized zero has sign 0.
    pub fn sign(&self) -> i32 {
        if let Some(value) = self.small() {
            let nonzero = i32::from(value.magnitude != 0);
            return if value.negative { -nonzero } else { nonzero };
        }
        let value = self.raw();
        if value.is_zero() {
            0
        } else if value.is_negative() {
            -1
        } else {
            1
        }
    }
    /// Tests numerical zero, including uninitialized zero.
    pub fn is_zero(&self) -> bool {
        self.sign() == 0
    }
    /// Tests whether the numerical value differs from zero.
    pub fn is_not_zero(&self) -> bool {
        !self.is_zero()
    }
    /// Tests whether the numerical value is strictly greater than zero.
    pub fn is_positive(&self) -> bool {
        self.sign() > 0
    }
    /// Tests whether the numerical value is strictly less than zero.
    pub fn is_negative(&self) -> bool {
        self.sign() < 0
    }
    /// Negates the coefficient, preserving scale and initializing the result.
    pub fn neg(&self) -> Self {
        if let Some(value) = self.small() {
            return Self::from_small(Small::new(value.magnitude, !value.negative), self.scale);
        }
        Self::from_parts(-self.raw(), self.scale)
    }
    /// Returns the absolute value, preserving scale and initializing the result.
    pub fn abs(&self) -> Self {
        if let Some(value) = self.small() {
            return Self::from_small(Small::new(value.magnitude, false), self.scale);
        }
        Self::from_parts(self.raw().abs(), self.scale)
    }
    /// Go-compatible three-way comparison (-1, 0, 1).
    #[allow(clippy::should_implement_trait)]
    pub fn cmp(&self, other: &Self) -> i32 {
        self.cmp_value(other) as i32
    }
    /// Compares numerical values; scale and initialization state do not affect equality.
    pub fn equal(&self, other: &Self) -> bool {
        self == other
    }
    /// Tests numerical inequality, ignoring representation differences.
    pub fn not_equal(&self, other: &Self) -> bool {
        self != other
    }
    /// Tests numerical strict greater-than.
    pub fn gt(&self, other: &Self) -> bool {
        self > other
    }
    /// Tests numerical greater-than-or-equal.
    pub fn gte(&self, other: &Self) -> bool {
        self >= other
    }
    /// Tests numerical strict less-than.
    pub fn lt(&self, other: &Self) -> bool {
        self < other
    }
    /// Tests numerical less-than-or-equal.
    pub fn lte(&self, other: &Self) -> bool {
        self <= other
    }
    /// Preserves the first operand's representation on equality.
    pub fn max(&self, other: &Self) -> Self {
        if self >= other {
            self.clone()
        } else {
            other.clone()
        }
    }
    /// Returns the smaller value, preserving the first operand's representation on equality.
    pub fn min(&self, other: &Self) -> Self {
        if self <= other {
            self.clone()
        } else {
            other.clone()
        }
    }

    fn cmp_value(&self, other: &Self) -> Ordering {
        let sign = self.sign();
        let sign2 = other.sign();
        if sign != sign2 {
            return sign.cmp(&sign2);
        }
        if sign == 0 {
            return Ordering::Equal;
        }
        if let (Some(left), Some(right)) = (self.small(), other.small()) {
            let magnitude = if self.scale <= other.scale {
                left.abs_cmp(right, other.scale - self.scale)
            } else {
                right.abs_cmp(left, self.scale - other.scale).reverse()
            };
            return if sign < 0 {
                magnitude.reverse()
            } else {
                magnitude
            };
        }
        if self.scale == other.scale {
            return self.raw().cmp(other.raw());
        }
        if self.scale > other.scale {
            return other.cmp_value(self).reverse();
        }
        // Compare conservative bit-length bounds before constructing 10^shift.
        // Since 2^3 < 10 < 2^4, disjoint bounds decide the order even for
        // native-maximum scales; only overlapping bounds need exact alignment.
        let shift = (other.scale - self.scale) as u128;
        let a = self.raw().bits() as i128;
        let b = other.raw().bits() as i128;
        let gap = b - a;
        if gap < 0 || shift > (gap / 3) as u128 {
            return sign.cmp(&0);
        }
        if gap > 0 && shift <= ((gap - 1) / 4) as u128 {
            return 0.cmp(&sign);
        }
        (self.raw() * pow10(other.scale - self.scale)).cmp(other.raw())
    }
}

impl FromStr for Decimal {
    type Err = DecimalError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let invalid = || DecimalError::new(ErrorKind::InvalidFormat, "invalid decimal text");
        let text = text.trim();
        let (mantissa, exponent) = if let Some(i) = text.find(['e', 'E']) {
            (
                &text[..i],
                text[i + 1..].parse::<i32>().map_err(|_| invalid())?,
            )
        } else {
            (text, 0)
        };
        let negative = mantissa.starts_with('-');
        let mantissa = mantissa.strip_prefix(['+', '-']).unwrap_or(mantissa);
        let (whole, fraction) = if let Some((a, b)) = mantissa.split_once('.') {
            if a.is_empty() || b.is_empty() {
                return Err(invalid());
            }
            (a, b)
        } else {
            (mantissa, "")
        };
        if whole.is_empty() {
            return Err(invalid());
        }
        let scale = fraction.len() as i128 - i128::from(exponent);
        if scale.abs() > MAX_WIRE_SCALE as i128 {
            return Err(invalid());
        }
        let mut digits = whole.bytes().chain(fraction.bytes());
        let len = whole.len() + fraction.len();
        if len <= 19 {
            let magnitude = parse_u64_digits(digits).ok_or_else(invalid)?;
            if let Some(value) = parsed_small(u128::from(magnitude), negative, scale) {
                return Ok(value);
            }
        } else if len <= 39 {
            // 19-digit blocks fit in u64. Combine with u128 only at block boundaries.
            let magnitude = if whole.len() <= 19 && fraction.len() <= 19 {
                let integer = parse_u64_digits(whole.bytes()).ok_or_else(invalid)?;
                let fractional = parse_u64_digits(fraction.bytes()).ok_or_else(invalid)?;
                Some(
                    u128::from(integer) * small_pow10(fraction.len()).unwrap()
                        + u128::from(fractional),
                )
            } else {
                let first = parse_u64_digits(digits.by_ref().take(19)).ok_or_else(invalid)?;
                let second_len = (len - 19).min(19);
                let second =
                    parse_u64_digits(digits.by_ref().take(second_len)).ok_or_else(invalid)?;
                let magnitude =
                    u128::from(first) * small_pow10(second_len).unwrap() + u128::from(second);
                if len == 39 {
                    let last = parse_u64_digits(digits).ok_or_else(invalid)?;
                    magnitude
                        .checked_mul(10)
                        .and_then(|n| n.checked_add(u128::from(last)))
                } else {
                    Some(magnitude)
                }
            };
            if let Some(value) = magnitude.and_then(|n| parsed_small(n, negative, scale)) {
                return Ok(value);
            }
        } else if !digits.all(|byte| byte.is_ascii_digit()) {
            return Err(invalid());
        }
        let mut coefficient = parse_big_coefficient(whole, fraction);
        if scale < 0 && !coefficient.is_zero() {
            coefficient *= pow10((-scale) as usize);
        }
        if negative {
            coefficient = -coefficient;
        }
        let result_scale = if coefficient.is_zero() {
            0
        } else {
            scale.max(0) as usize
        };
        Ok(Self::from_parts(coefficient, result_scale))
    }
}

fn parse_u64_digits(digits: impl Iterator<Item = u8>) -> Option<u64> {
    let mut magnitude = 0;
    for byte in digits {
        let digit = byte.wrapping_sub(b'0');
        if digit > 9 {
            return None;
        }
        magnitude = magnitude * 10 + u64::from(digit);
    }
    Some(magnitude)
}

fn parsed_small(magnitude: u128, negative: bool, scale: i128) -> Option<Decimal> {
    let value = Small::new(magnitude, negative);
    if magnitude == 0 {
        Some(Decimal::from_small(value, 0))
    } else if scale < 0 {
        Some(Decimal::from_small(value.scale_up((-scale) as usize)?, 0))
    } else {
        Some(Decimal::from_small(value, scale as usize))
    }
}

fn parse_big_coefficient(whole: &str, fraction: &str) -> BigInt {
    if fraction.is_empty() {
        return BigInt::parse_bytes(whole.as_bytes(), 10).expect("validated decimal digits");
    }
    let mut digits = Vec::with_capacity(whole.len() + fraction.len());
    digits.extend_from_slice(whole.as_bytes());
    digits.extend_from_slice(fraction.as_bytes());
    BigInt::parse_bytes(&digits, 10).expect("validated decimal digits")
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.string())
    }
}
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp_value(other) == Ordering::Equal
    }
}
impl Eq for Decimal {}
impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(Ord::cmp(self, other))
    }
}
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        self.cmp_value(other)
    }
}
/// Returns an initialized zero at scale zero.
pub fn zero() -> Decimal {
    Decimal::new(0)
}
/// Returns one at scale zero.
pub fn one() -> Decimal {
    Decimal::new(1)
}
/// Returns ten at scale zero.
pub fn ten() -> Decimal {
    Decimal::new(10)
}
/// Returns one hundred at scale zero.
pub fn hundred() -> Decimal {
    Decimal::new(100)
}
/// Returns the larger value, preserving the first operand's representation on equality.
pub fn max(a: &Decimal, b: &Decimal) -> Decimal {
    Decimal::max(a, b)
}
/// Returns the smaller value, preserving the first operand's representation on equality.
pub fn min(a: &Decimal, b: &Decimal) -> Decimal {
    Decimal::min(a, b)
}
/// Tests the inclusive numerical range `lower <= v <= upper`.
pub fn between(v: &Decimal, lower: &Decimal, upper: &Decimal) -> bool {
    v >= lower && v <= upper
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::Barrier, thread};

    #[test]
    fn inline_coefficients_promote_and_demote_at_the_unsigned_boundary() {
        let max = Decimal::from(u128::MAX);
        let one = Decimal::new(1);
        let wide = max.add(&one);
        assert!(wide.small().is_none());
        assert!(wide.neg().small().is_none());
        assert_eq!(wide.sub(&one).small().unwrap().magnitude, u128::MAX);
        let min = wide.neg().add(&one);
        assert!(min.small().unwrap().negative);
        assert_eq!(min.small().unwrap().magnitude, u128::MAX);
        assert_eq!(min.to_string(), format!("-{}", u128::MAX));
        let zero = min.add(&max);
        assert_eq!(zero.small().unwrap().magnitude, 0);
        assert!(!zero.small().unwrap().negative);
        assert!(!zero.is_nil());
    }

    #[test]
    fn small_arithmetic_leaves_the_thread_safe_coefficient_borrow_lazy() {
        let a = Decimal::must_from_string("1234.565");
        let b = Decimal::must_from_string("-3.1275");
        assert_eq!(a.add(&b).string(), "1231.4375");
        assert_eq!(a.mul_exact(&b).unwrap().string(), "-3861.1020375");
        assert_eq!(a.round_with_prec(2).unwrap().string(), "1234.56");
        let Coefficient::Inline { borrowed, .. } = &a.coefficient else {
            panic!("money coefficient must be inline");
        };
        assert!(borrowed.get().is_none());

        let start = Barrier::new(4);
        thread::scope(|scope| {
            let borrows: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        a.coefficient()
                    })
                })
                .collect();
            for borrow in borrows {
                let value = borrow.join().unwrap();
                assert_eq!(*value, BigInt::from(1234565));
                assert!(std::ptr::eq(value, a.coefficient()));
            }
        });
        assert!(borrowed.get().is_some());
    }
}
