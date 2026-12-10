use crate::{
    Decimal, DecimalError, ErrorKind,
    integer::{MAX_WIRE_SCALE, Small},
};
use num_bigint::{BigInt, Sign};
/// Byte length of Go's big-endian precision prefix.
pub const PRECISION_FIXED_SIZE: usize = 4;
impl Decimal {
    /// Go precision prefix followed by math/big.Int Gob version/sign/magnitude.
    pub fn marshal_binary(&self) -> Result<Vec<u8>, DecimalError> {
        if self.is_nil() {
            return Ok(Vec::new());
        }
        let d = self.strip_trailing_zeros();
        if d.scale > MAX_WIRE_SCALE {
            return Err(DecimalError::new(
                ErrorKind::InvalidPrecision,
                "binary scale exceeds budget",
            ));
        }
        let inline;
        let owned;
        let (negative, magnitude) = if let Some(value) = d.small() {
            inline = value.magnitude.to_be_bytes();
            let start = value.magnitude.leading_zeros() as usize / 8;
            (value.negative, &inline[start..])
        } else {
            let (sign, magnitude) = d.raw().to_bytes_be();
            owned = magnitude;
            (sign == Sign::Minus, owned.as_slice())
        };
        let mut bytes = Vec::with_capacity(PRECISION_FIXED_SIZE + 1 + magnitude.len());
        bytes.extend_from_slice(&(d.scale as u32).to_be_bytes());
        bytes.push(if negative { 3 } else { 2 });
        bytes.extend_from_slice(magnitude);
        Ok(bytes)
    }
    /// Decodes the Go precision/Gob payload, replacing the receiver only on success.
    /// Empty bytes create initialized zero. Invalid headers or scale above 131072 return `Unmarshal`.
    pub fn unmarshal_binary(&mut self, bytes: &[u8]) -> Result<(), DecimalError> {
        let invalid =
            || DecimalError::new(ErrorKind::Unmarshal, "invalid Go decimal binary encoding");
        if bytes.is_empty() {
            *self = Self::new(0);
            return Ok(());
        }
        if bytes.len() < PRECISION_FIXED_SIZE {
            return Err(invalid());
        }
        let scale = u32::from_be_bytes(bytes[..4].try_into().unwrap());
        // Fixed-width validation precedes native conversion, including on 32-bit.
        if scale > MAX_WIRE_SCALE as u32 {
            return Err(invalid());
        }
        let Some((&header, magnitude)) = bytes[4..].split_first() else {
            *self = Self::from_small(Small::new(0, false), scale as usize);
            return Ok(());
        };
        if header >> 1 != 1 {
            return Err(invalid());
        }
        let negative = header & 1 == 1;
        *self = if magnitude.len() <= 16 {
            let mut inline = [0; 16];
            inline[16 - magnitude.len()..].copy_from_slice(magnitude);
            Self::from_small(
                Small::new(u128::from_be_bytes(inline), negative),
                scale as usize,
            )
        } else {
            let sign = if negative { Sign::Minus } else { Sign::Plus };
            Self::from_parts(BigInt::from_bytes_be(sign, magnitude), scale as usize)
        };
        Ok(())
    }
}
