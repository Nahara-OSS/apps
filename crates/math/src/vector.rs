use std::ops::{Add, Div, Mul, Sub};

use num_traits::{AsPrimitive, Float, One, Zero};

macro_rules! vec_struct {
    ($sname:ident<$typaram:ident> {
        $ifname:ident: $ityparam2:ty,
        $($fname:ident: $typaram2:ty),*
    }) => {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $sname<$typaram> {
            pub $ifname: $ityparam2,
            $(pub $fname: $typaram2),*
        }

        impl<$typaram: Add<Output = $typaram>> $sname<$typaram> {
            /// Calculate sum of all elements in vector
            #[inline]
            pub fn sum(self) -> $typaram {
                self.$ifname $(+ self.$fname)*
            }
        }

        impl<$typaram: Add<Output = $typaram> + Mul<Output = $typaram>> $sname<$typaram> {
            /// Calculate dot product of 2 vectors
            #[inline]
            pub fn dot(a: Self, b: Self) -> $typaram {
                a.$ifname * b.$ifname $(+ a.$fname * b.$fname)*
            }
        }

        impl<$typaram: Add<Output = $typaram> + Mul<Output = $typaram> + Copy> $sname<$typaram> {
            /// Calculate squared length of vector
            #[inline]
            pub fn len_sqr(self) -> $typaram {
                self.$ifname * self.$ifname $(+ self.$fname * self.$fname)*
            }
        }

        impl<$typaram: Float> $sname<$typaram> {
            /// Calculate length of vector
            #[inline]
            pub fn len(self) -> $typaram {
                self.len_sqr().sqrt()
            }

            /// Raise each element in vector by respective exponent in other vector
            #[inline]
            pub fn pow(self, exp: impl Into<Self>) -> Self {
                let exp = exp.into();

                Self {
                    $ifname: self.$ifname.powf(exp.$ifname),
                    $($fname: self.$fname.powf(exp.$fname)),*
                }
            }

            /// Apply square root on all elements in vector
            #[inline]
            pub fn sqrt(self) -> Self {
                Self {
                    $ifname: self.$ifname.sqrt(),
                    $($fname: self.$fname.sqrt()),*
                }
            }

            /// Apply cube root on all elements in vector
            #[inline]
            pub fn cbrt(self) -> Self {
                Self {
                    $ifname: self.$ifname.cbrt(),
                    $($fname: self.$fname.cbrt()),*
                }
            }

            /// Apply absolute on all elements in vector
            #[inline]
            pub fn abs(self) -> Self {
                Self {
                    $ifname: self.$ifname.abs(),
                    $($fname: self.$fname.abs()),*
                }
            }
        }

        impl<$typaram> $sname<$typaram> {
            /// Cast all elements to other primitive type
            #[inline]
            pub fn as_<T: 'static + Copy>(self) -> $sname<T> where $typaram: AsPrimitive<T> {
                $sname {
                    $ifname: self.$ifname.as_(),
                    $($fname: self.$fname.as_()),*,
                }
            }
        }

        impl<$typaram: PartialOrd> $sname<$typaram> {
            /// Compare each element
            #[inline]
            pub fn lt(self, rhs: impl Into<Self>) -> $sname<bool> {
                let rhs = rhs.into();

                $sname {
                    $ifname: self.$ifname < rhs.$ifname,
                    $($fname: self.$fname < rhs.$fname),*
                }
            }

            /// Compare each element
            #[inline]
            pub fn lq(self, rhs: impl Into<Self>) -> $sname<bool> {
                let rhs = rhs.into();

                $sname {
                    $ifname: self.$ifname <= rhs.$ifname,
                    $($fname: self.$fname <= rhs.$fname),*
                }
            }

            /// Compare each element
            #[inline]
            pub fn gt(self, rhs: impl Into<Self>) -> $sname<bool> {
                let rhs = rhs.into();

                $sname {
                    $ifname: self.$ifname > rhs.$ifname,
                    $($fname: self.$fname > rhs.$fname),*
                }
            }

            /// Compare each element
            #[inline]
            pub fn ge(self, rhs: impl Into<Self>) -> $sname<bool> {
                let rhs = rhs.into();

                $sname {
                    $ifname: self.$ifname >= rhs.$ifname,
                    $($fname: self.$fname >= rhs.$fname),*
                }
            }
        }

        impl $sname<bool> {
            /// `true` when all elements are `true`
            pub fn all(self) -> bool {
                let result = self.$ifname;
                $(let result = result && self.$fname;)*
                result
            }

            /// `true` when at least 1 element is `true`
            pub fn some(self) -> bool {
                let result = self.$ifname;
                $(let result = result || self.$fname;)*
                result
            }
        }

        impl<$typaram> From<$sname<$typaram>> for ($ityparam2, $($typaram2),*) {
            #[inline]
            fn from(value: $sname<$typaram>) -> Self {
                (value.$ifname, $(value.$fname),*)
            }
        }

        impl<$typaram> From<($ityparam2, $($typaram2),*)> for $sname<$typaram> {
            #[inline]
            fn from(value: ($ityparam2, $($typaram2),*)) -> Self {
                let ($ifname, $($fname),*) = value;
                Self { $ifname, $($fname),* }
            }
        }

        impl<$typaram: Copy> From<$typaram> for $sname<$typaram> {
            #[inline]
            fn from(value: $typaram) -> Self {
                Self {
                    $ifname: value,
                    $($fname: value),*
                }
            }
        }

        impl<$typaram: Zero> Zero for $sname<$typaram> {
            #[inline]
            fn zero() -> Self {
                Self {
                    $ifname: $typaram::zero(),
                    $($fname: $typaram::zero()),*
                }
            }

            #[inline]
            fn is_zero(&self) -> bool {
                self.x.is_zero() && self.y.is_zero()
            }
        }

        impl<$typaram: One> One for $sname<$typaram> {
            #[inline]
            fn one() -> Self {
                Self {
                    $ifname: $typaram::one(),
                    $($fname: $typaram::one()),*
                }
            }
        }

        impl<$typaram: Add<Output = $typaram>> Add for $sname<$typaram> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self::Output {
                Self {
                    $ifname: self.$ifname + rhs.$ifname,
                    $($fname: self.$fname + rhs.$fname),*
                }
            }
        }

        impl<$typaram: Sub<Output = $typaram>> Sub for $sname<$typaram> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Self {
                    $ifname: self.$ifname - rhs.$ifname,
                    $($fname: self.$fname - rhs.$fname),*
                }
            }
        }

        impl<$typaram: Mul<Output = $typaram>> Mul for $sname<$typaram> {
            type Output = Self;

            #[inline]
            fn mul(self, rhs: Self) -> Self::Output {
                Self {
                    $ifname: self.$ifname * rhs.$ifname,
                    $($fname: self.$fname * rhs.$fname),*
                }
            }
        }

        impl<$typaram: Div<Output = $typaram>> Div for $sname<$typaram> {
            type Output = Self;

            #[inline]
            fn div(self, rhs: Self) -> Self::Output {
                Self {
                    $ifname: self.$ifname / rhs.$ifname,
                    $($fname: self.$fname / rhs.$fname),*
                }
            }
        }
    };
}

vec_struct!(Vec2<E> {
    x: E,
    y: E
});

vec_struct!(Vec3<E> {
    x: E,
    y: E,
    z: E
});

vec_struct!(Vec4<E> {
    x: E,
    y: E,
    z: E,
    w: E
});

impl<E: Sub<Output = E> + Mul<Output = E> + Copy> Vec3<E> {
    /// Calculate cross product of 2 vectors
    pub fn cross(a: Self, b: Self) -> Self {
        Self {
            x: a.y * b.z - a.z * b.y,
            y: a.z * b.x - a.x * b.z,
            z: a.x * b.y - a.y * b.x,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::vector::Vec3;

    #[test]
    fn vector_test() {
        let a = Vec3::from((1, 2, 3));
        let b = Vec3::from((2, 3, 4));
        assert_eq!((1, 2, 3), a.into());
        assert_eq!((2, 3, 4), b.into());
        assert_eq!((1 + 2, 2 + 3, 3 + 4), (a + b).into());
        assert_eq!((1 - 2, 2 - 3, 3 - 4), (a - b).into());
        assert_eq!((1 * 2, 2 * 3, 3 * 4), (a * b).into());
        assert_eq!((1 / 2, 2 / 3, 3 / 4), (a / b).into());
        assert_eq!(1 + 2 + 3, a.sum());
        assert_eq!(1 + 4 + 9, a.len_sqr());
        assert_eq!(1 * 2 + 2 * 3 + 3 * 4, Vec3::dot(a, b));
        assert_eq!(
            (2 * 4 - 3 * 3, 3 * 2 - 1 * 4, 1 * 3 - 2 * 2),
            Vec3::cross(a, b).into()
        );
    }
}
