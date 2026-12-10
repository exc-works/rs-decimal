use crate::{DecimalError, ErrorKind, error::error};
use num_bigint::BigInt;
use num_integer::Integer;
use std::cmp::Ordering;

// Text final-scale magnitude and Go binary scale are wire-format boundaries.
// They are not limits on coefficients or direct constructors.
pub(crate) const MAX_WIRE_SCALE: usize = 1 << 17;

// Root/log/exp algorithms use a separate decimal working-size budget.
// Equal values do not make the wire and calculation policies interchangeable.
pub(crate) const MAX_CALCULATION_DIGITS: usize = 1 << 17;

/// Signed magnitude so positive and negative coefficients can use all 128 bits.
#[derive(Clone, Copy)]
pub(crate) struct Small {
    pub(crate) magnitude: u128,
    pub(crate) negative: bool,
}

impl Small {
    pub(crate) fn new(magnitude: u128, negative: bool) -> Self {
        Self {
            magnitude,
            negative: negative && magnitude != 0,
        }
    }

    pub(crate) fn signed(value: i128) -> Self {
        Self::new(value.unsigned_abs(), value < 0)
    }

    pub(crate) fn to_big(self) -> BigInt {
        let value = BigInt::from(self.magnitude);
        if self.negative { -value } else { value }
    }

    pub(crate) fn scale_up(self, places: usize) -> Option<Self> {
        if places == 0 || self.magnitude == 0 {
            return Some(self);
        }
        let magnitude = self.magnitude.checked_mul(small_pow10(places)?)?;
        Some(Self::new(magnitude, self.negative))
    }

    pub(crate) fn add(self, rhs: Self, subtract: bool) -> Option<Self> {
        let rhs_negative = rhs.negative ^ subtract;
        if self.negative == rhs_negative {
            let sum = self.magnitude.checked_add(rhs.magnitude)?;
            Some(Self::new(sum, self.negative))
        } else if self.magnitude >= rhs.magnitude {
            Some(Self::new(self.magnitude - rhs.magnitude, self.negative))
        } else {
            Some(Self::new(rhs.magnitude - self.magnitude, rhs_negative))
        }
    }

    pub(crate) fn mul(self, rhs: Self) -> Option<Self> {
        let magnitude = self.magnitude.checked_mul(rhs.magnitude)?;
        Some(Self::new(magnitude, self.negative ^ rhs.negative))
    }

    pub(crate) fn abs_cmp(self, rhs: Self, shift: usize) -> Ordering {
        self.scale_up(shift)
            .map_or(Ordering::Greater, |left| left.magnitude.cmp(&rhs.magnitude))
    }
}

const SMALL_POW10: [u128; 39] = {
    let mut powers = [1; 39];
    let mut i = 1;
    while i < powers.len() {
        powers[i] = powers[i - 1] * 10;
        i += 1;
    }
    powers
};

pub(crate) fn small_pow10(places: usize) -> Option<u128> {
    SMALL_POW10.get(places).copied()
}

pub(crate) fn small_div_rem(n: u128, d: u128) -> (u128, u128) {
    // The common case can use the target's native 64-bit division directly.
    if (n | d) <= u64::MAX as u128 {
        let (n, d) = (n as u64, d as u64);
        (u128::from(n / d), u128::from(n % d))
    } else {
        let q = n / d;
        (q, n - q * d)
    }
}

pub(crate) fn precision(p: isize) -> Result<usize, DecimalError> {
    if p < 0 {
        return Err(error(ErrorKind::InvalidPrecision));
    }
    Ok(p as usize)
}

pub(crate) fn pow10(exponent: usize) -> BigInt {
    pow_integer(BigInt::from(10), exponent)
}

pub(crate) fn pow_integer(mut power: BigInt, mut exponent: usize) -> BigInt {
    let mut value = BigInt::from(1);
    while exponent > 0 {
        if exponent & 1 != 0 {
            value *= &power;
        }
        exponent >>= 1;
        if exponent > 0 {
            power = &power * &power;
        }
    }
    value
}

pub(crate) fn trunc_div_rem(a: &BigInt, b: &BigInt) -> (BigInt, BigInt) {
    a.div_rem(b)
}
pub(crate) fn floor_div(a: &BigInt, b: &BigInt) -> BigInt {
    a.div_floor(b)
}
pub(crate) fn ceil_div(a: &BigInt, b: &BigInt) -> BigInt {
    a.div_ceil(b)
}
