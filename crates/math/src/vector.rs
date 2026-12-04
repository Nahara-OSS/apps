use std::ops::{Add, Div, Mul, Sub};

macro_rules! vec_struct {
    ($sname:ident<$typaram:ident> { $($fname:ident: $typaram2:ty),* }) => {
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $sname<$typaram> {
            $(pub $fname: $typaram2),*
        }

        impl<$typaram> From<$sname<$typaram>> for ($($typaram2),*) {
            #[inline]
            fn from(value: $sname<$typaram>) -> Self {
                ($(value.$fname),*)
            }
        }

        impl<$typaram> From<($($typaram2),*)> for $sname<$typaram> {
            #[inline]
            fn from(value: ($($typaram2),*)) -> Self {
                let ($($fname),*) = value;
                Self { $($fname),* }
            }
        }

        impl<$typaram> Add for $sname<$typaram> where $typaram: Add<Output = $typaram> {
            type Output = Self;

            #[inline]
            fn add(self, rhs: Self) -> Self::Output {
                Self { $($fname: self.$fname + rhs.$fname),* }
            }
        }

        impl<$typaram> Sub for $sname<$typaram> where $typaram: Sub<Output = $typaram> {
            type Output = Self;

            #[inline]
            fn sub(self, rhs: Self) -> Self::Output {
                Self { $($fname: self.$fname - rhs.$fname),* }
            }
        }

        impl<$typaram> Mul for $sname<$typaram> where $typaram: Mul<Output = $typaram> {
            type Output = Self;

            #[inline]
            fn mul(self, rhs: Self) -> Self::Output {
                Self { $($fname: self.$fname * rhs.$fname),* }
            }
        }

        impl<$typaram> Div for $sname<$typaram> where $typaram: Div<Output = $typaram> {
            type Output = Self;

            #[inline]
            fn div(self, rhs: Self) -> Self::Output {
                Self { $($fname: self.$fname / rhs.$fname),* }
            }
        }
    };
}

macro_rules! impl_vec_len {
    ($sname:ident<$type:ty>: ($v:ident) => $exp:expr) => {
        impl $sname<$type> {
            /// Get length of the vector
            pub fn len(&self) -> $type {
                let $v = self;
                $exp
            }
        }
    };
}

vec_struct!(Vec2<E> { x: E, y: E });
vec_struct!(Vec3<E> { x: E, y: E, z: E });
vec_struct!(Vec4<E> { x: E, y: E, z: E, w: E });

impl_vec_len!(Vec2<f32>: (v) => f32::sqrt(v.x * v.x + v.y * v.y));
impl_vec_len!(Vec3<f32>: (v) => f32::sqrt(v.x * v.x + v.y * v.y + v.z * v.z));
impl_vec_len!(Vec4<f32>: (v) => f32::sqrt(v.x * v.x + v.y * v.y + v.z * v.z + v.w * v.w));
impl_vec_len!(Vec2<f64>: (v) => f64::sqrt(v.x * v.x + v.y * v.y));
impl_vec_len!(Vec3<f64>: (v) => f64::sqrt(v.x * v.x + v.y * v.y + v.z * v.z));
impl_vec_len!(Vec4<f64>: (v) => f64::sqrt(v.x * v.x + v.y * v.y + v.z * v.z + v.w * v.w));
