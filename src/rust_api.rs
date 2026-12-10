use crate::{BigInt, Decimal, DecimalError, RoundingMode, integer::Small};
use num_traits::ToPrimitive;
use std::ops::{Add, Neg, Sub};

/// Moves an arbitrary-size integer into an initialized scale-zero Decimal.
///
/// ```
/// use rs_decimal::{BigInt, Decimal};
/// let coefficient = BigInt::from(123);
/// let d = Decimal::from(coefficient);
/// assert_eq!(d.to_string(), "123");
/// assert_eq!(d.scale(), 0);
/// ```
impl From<BigInt> for Decimal {
    fn from(value: BigInt) -> Self {
        Self::from_owned_parts(value, 0)
    }
}

macro_rules! from_integer {
    ($($integer:ty),* $(,)?) => { $(
        #[doc = concat!(
            "Converts `", stringify!($integer), "` exactly into an initialized scale-zero Decimal.\n\n",
            "```\nuse rs_decimal::Decimal;\nlet input: ", stringify!($integer), " = 42;\n",
            "let d = Decimal::from(input);\nassert_eq!(d.to_string(), \"42\");\n",
            "assert_eq!(d.scale(), 0);\nassert!(!d.is_nil());\n```"
        )]
        impl From<$integer> for Decimal {
            fn from(value: $integer) -> Self {
                let coefficient = value.to_u128().map_or_else(
                    || Small::signed(value as i128),
                    |magnitude| Small::new(magnitude, false),
                );
                Self::from_small(coefficient, 0)
            }
        }
    )* };
}
from_integer!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

/// Adds borrowed values exactly at the larger scale, without consuming inputs.
///
/// ```
/// use rs_decimal::Decimal;
/// let a = Decimal::from(2);
/// let b = Decimal::new_with_prec(25, 2).unwrap();
/// assert_eq!((&a + &b).string_with_trailing_zeros(), "2.25");
/// assert_eq!(a.to_string(), "2");
/// ```
impl Add<&Decimal> for &Decimal {
    type Output = Decimal;
    fn add(self, other: &Decimal) -> Decimal {
        Decimal::add(self, other)
    }
}

/// Subtracts borrowed values exactly at the larger scale, without consuming inputs.
///
/// ```
/// use rs_decimal::Decimal;
/// let a = Decimal::from(2);
/// let b = Decimal::new_with_prec(25, 2).unwrap();
/// assert_eq!((&a - &b).string_with_trailing_zeros(), "1.75");
/// assert_eq!(b.to_string(), "0.25");
/// ```
impl Sub<&Decimal> for &Decimal {
    type Output = Decimal;
    fn sub(self, other: &Decimal) -> Decimal {
        Decimal::sub(self, other)
    }
}

/// Negates a borrowed value, preserving scale and initializing the result.
///
/// ```
/// use rs_decimal::Decimal;
/// let d = Decimal::new_with_prec(1230, 2).unwrap();
/// assert_eq!((-&d).string_with_trailing_zeros(), "-12.30");
/// assert_eq!(d.to_string(), "12.3");
/// ```
impl Neg for &Decimal {
    type Output = Decimal;
    fn neg(self) -> Decimal {
        Decimal::neg(self)
    }
}

/// Validates an external mode discriminant without panicking.
/// Values 0 through 6 follow the pinned Go mode mapping; other values return
/// [`crate::ErrorKind::InvalidArgument`], just like [`Self::from_raw`].
///
/// ```
/// use rs_decimal::{ErrorKind, RoundingMode};
/// assert_eq!(RoundingMode::try_from(5)?, RoundingMode::HalfEven);
/// assert!(RoundingMode::try_from(7).unwrap_err().matches(ErrorKind::InvalidArgument));
/// # Ok::<(), rs_decimal::DecimalError>(())
/// ```
impl TryFrom<i32> for RoundingMode {
    type Error = DecimalError;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        Self::from_raw(value)
    }
}
