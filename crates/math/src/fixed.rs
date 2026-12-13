//! Fixed-point decimals

use std::error::Error;

pub trait Fixed {}

macro_rules! impl_fixed {
    (
        name: $name:ident,
        fmt_name: $fmtname:expr,
        inner: $inner:ty,
        mul_type: $multype:ty,
        fract_bits: $fractbits:expr,
        zero_bits: $zero:expr,
        one_bits: $one:expr,
        min_float: $minfloat:expr,
        max_float: $maxfloat:expr
    ) => {
        /// Fixed-point decimal number
        ///
        /// # Conversion
        ///
        /// To convert from [f32] or [f64] to this fixed-point decimal number, use the [TryInto::try_into] method.
        #[repr(transparent)]
        #[derive(Clone, Copy, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name($inner);

        impl Fixed for $name {}

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
                let x: f64 = (*self).into();
                write!(f, "{x}")
            }
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
                write!(f, "{}(0x{:08x})", $fmtname, self.0)
            }
        }

        impl $name {
            const ONE_BITS: $inner = 1 << $fractbits;
            const SCALE_F32: f32 = Self::ONE_BITS as f32;
            const SCALE_F64: f64 = Self::ONE_BITS as f64;

            #[inline]
            pub const fn to_bits(self) -> $inner {
                self.0
            }

            #[inline]
            pub const fn from_bits(bits: $inner) -> Self {
                Self(bits)
            }
        }

        impl TryFrom<f32> for $name {
            type Error = IntoFixedError;

            fn try_from(value: f32) -> Result<Self, Self::Error> {
                match value {
                    _ if value.is_nan() => Err(Self::Error::NaN),
                    _ if value < $minfloat || value >= $maxfloat => Err(Self::Error::Overflow),
                    _ => Ok(Self((value * Self::SCALE_F32) as $inner)),
                }
            }
        }

        impl TryFrom<f64> for $name {
            type Error = IntoFixedError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                match value {
                    _ if value.is_nan() => Err(Self::Error::NaN),
                    _ if value < $minfloat || value >= $maxfloat => Err(Self::Error::Overflow),
                    _ => Ok(Self((value * Self::SCALE_F64) as $inner)),
                }
            }
        }

        impl From<$name> for f32 {
            #[inline]
            fn from(value: $name) -> Self {
                value.0 as Self / $name::SCALE_F32
            }
        }

        impl From<$name> for f64 {
            #[inline]
            fn from(value: $name) -> Self {
                value.0 as Self / $name::SCALE_F64
            }
        }

        impl std::ops::Add for $name {
            type Output = $name;

            #[inline]
            fn add(self, rhs: Self) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }

        impl std::ops::Sub for $name {
            type Output = $name;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Self(self.0 - rhs.0)
            }
        }

        impl std::ops::Mul for $name {
            type Output = $name;

            #[inline]
            fn mul(self, rhs: Self) -> Self::Output {
                let lhs = self.0 as $multype;
                let rhs = rhs.0 as $multype;
                let out = (lhs * rhs) >> $fractbits;
                Self(out as $inner)
            }
        }

        impl std::ops::Div for $name {
            type Output = $name;

            #[inline]
            fn div(self, rhs: Self) -> Self::Output {
                let lhs = self.0 as $multype;
                let rhs = rhs.0 as $multype;
                let out = (lhs << $fractbits) / rhs;
                Self(out as $inner)
            }
        }

        impl std::ops::Rem for $name {
            type Output = $name;

            #[inline]
            fn rem(self, rhs: Self) -> Self::Output {
                let div = self / rhs;
                let whole = Self((div.0 >> $fractbits) << $fractbits);
                self - (whole * rhs)
            }
        }

        impl num_traits::Zero for $name {
            #[inline]
            fn zero() -> Self {
                Self($zero)
            }

            #[inline]
            fn is_zero(&self) -> bool {
                self.0 == $zero
            }
        }

        impl num_traits::One for $name {
            #[inline]
            fn one() -> Self {
                Self($one)
            }
        }
    };
}

impl_fixed! {
    name: S15F16,
    fmt_name: "S15F16",
    inner: i32,
    mul_type: i64,
    fract_bits: 16,
    zero_bits: 0x00000000,
    one_bits: 0x00010000,
    min_float: -32768.0,
    max_float: 32768.0
}

impl_fixed! {
    name: U16F16,
    fmt_name: "U16F16",
    inner: u32,
    mul_type: u64,
    fract_bits: 0,
    zero_bits: 0x00000000,
    one_bits: 0x00010000,
    min_float: 0.0,
    max_float: 65536.0
}

impl_fixed! {
    name: U1F15,
    fmt_name: "U1F15",
    inner: u16,
    mul_type: u32,
    fract_bits: 15,
    zero_bits: 0x0000,
    one_bits: 0x1000,
    min_float: 0.0,
    max_float: 2.0
}

impl_fixed! {
    name: U8F8,
    fmt_name: "U8F8",
    inner: u16,
    mul_type: u32,
    fract_bits: 8,
    zero_bits: 0x0000,
    one_bits: 0x0100,
    min_float: 0.0,
    max_float: 256.0
}

#[derive(Debug)]
pub enum IntoFixedError {
    Overflow,
    NaN,
}

impl Error for IntoFixedError {}

impl std::fmt::Display for IntoFixedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntoFixedError::Overflow => write!(f, "Input overflow"),
            IntoFixedError::NaN => write!(f, "Input is NaN"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::fixed::S15F16;

    #[test]
    fn s15f16_test() {
        let cases: [(u32, f32); _] = [
            (0x00000000, 0.0),
            (0x00010000, 1.0),
            (0xFFFF0000, -1.0),
            (0x00008000, 0.5),
            (0xFFFF8000, -0.5),
            (0x00000001, 0.000015258789),
            (0xFFFFFFFF, -0.000015258789),
            (0x7FFFFFFF, 32767.999985),
            (0x80000000, -32768.0),
        ];

        for (bits, expected) in cases {
            let actual = S15F16::from_bits(bits.cast_signed()).into();
            assert_eq!(expected, actual);
        }

        let cases: [(u32, u32, u32, &dyn Fn(S15F16, S15F16) -> S15F16); _] = [
            (0x00018000, 0x00024000, 0x0003C000, &|a, b| a + b),
            (0xFFFC8000, 0x00014000, 0xFFFDC000, &|a, b| a + b),
            (0x00018000, 0x00024000, 0xFFFF4000, &|a, b| a - b),
            (0x7FFF0000, 0x0000FFFF, 0x7FFFFFFF, &|a, b| a + b),
            (0x00028000, 0x00040000, 0x000A0000, &|a, b| a * b),
            (0xFFFD8000, 0xFFFC0000, 0x000A0000, &|a, b| a * b),
            (0x00004000, 0xFFFFE000, 0xFFFFF800, &|a, b| a * b),
            (0x00C80000, 0x00960000, 0x75300000, &|a, b| a * b),
            (0x00000100, 0x00000100, 0x00000001, &|a, b| a * b),
            (0x00000007, 0x00000007, 0x00000000, &|a, b| a * b),
            (0x00018000, 0x00000001, 0x00000001, &|a, b| a * b),
            (0xFFFE8000, 0x00000001, 0xFFFFFFFE, &|a, b| a * b),
            (0x000A0000, 0x00020000, 0x00050000, &|a, b| a / b),
            (0xFFF60000, 0xFFFE0000, 0x00050000, &|a, b| a / b),
            (0x00008000, 0x00004000, 0x00020000, &|a, b| a / b),
            (0x00010000, 0x00030000, 0x00005555, &|a, b| a / b),
            (0x00020000, 0x00030000, 0x0000AAAA, &|a, b| a / b),
            (0xFFFE0000, 0x00030000, 0xFFFF5556, &|a, b| a / b),
            (0x7D000000, 0x00008000, 0xFA000000, &|a, b| a / b),
            (0x00018000, 0x00010000, 0x00008000, &|a, b| a % b),
        ];

        for (a, b, expected, op) in cases {
            let a = S15F16::from_bits(a.cast_signed());
            let b = S15F16::from_bits(b.cast_signed());
            let expected = S15F16::from_bits(expected.cast_signed());
            let actual = op(a, b);
            assert_eq!(expected, actual);
        }
    }
}
