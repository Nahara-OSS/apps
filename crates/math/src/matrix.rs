use std::{
    fmt::Debug,
    ops::{Add, Div, Mul, Sub},
};

use num_traits::{AsPrimitive, Float, One, Zero};

use crate::{
    linear::solve_lu,
    vector::{Vec2, Vec3, Vec4},
};

/// 4D matrix
///
/// The implementation assumes the transformation will be applied on column vector (that is, the vector is premultipled
/// by matrix, or in other words, the equation is `M * v`). Transformations can be chained by multiplying matrices
/// together in reverse order (e.g. to move forward, scale and then move backward, the equation must be
/// `bwMat * scale * fwMat * v`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mat4x4<E> {
    pub m11: E,
    pub m21: E,
    pub m31: E,
    pub m41: E,
    pub m12: E,
    pub m22: E,
    pub m32: E,
    pub m42: E,
    pub m13: E,
    pub m23: E,
    pub m33: E,
    pub m43: E,
    pub m14: E,
    pub m24: E,
    pub m34: E,
    pub m44: E,
}

impl<E: Zero + One> Default for Mat4x4<E> {
    #[inline]
    fn default() -> Self {
        Self {
            m11: E::one(),
            m21: E::zero(),
            m31: E::zero(),
            m41: E::zero(),
            m12: E::zero(),
            m22: E::one(),
            m32: E::zero(),
            m42: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: E::one(),
            m43: E::zero(),
            m14: E::zero(),
            m24: E::zero(),
            m34: E::zero(),
            m44: E::one(),
        }
    }
}

impl<E> From<((E, E, E, E), (E, E, E, E), (E, E, E, E), (E, E, E, E))> for Mat4x4<E> {
    #[inline]
    fn from(value: ((E, E, E, E), (E, E, E, E), (E, E, E, E), (E, E, E, E))) -> Self {
        let (m1, m2, m3, m4) = value;
        let (m11, m12, m13, m14) = m1;
        let (m21, m22, m23, m24) = m2;
        let (m31, m32, m33, m34) = m3;
        let (m41, m42, m43, m44) = m4;

        Self {
            m11,
            m21,
            m31,
            m41,
            m12,
            m22,
            m32,
            m42,
            m13,
            m23,
            m33,
            m43,
            m14,
            m24,
            m34,
            m44,
        }
    }
}

impl<E> Mat4x4<E> {
    /// Cast all elements in matrix to other primitive type
    #[inline]
    pub fn as_<T>(self) -> Mat4x4<T>
    where
        E: AsPrimitive<T>,
        T: 'static + Copy,
    {
        Mat4x4 {
            m11: self.m11.as_(),
            m21: self.m21.as_(),
            m31: self.m31.as_(),
            m41: self.m41.as_(),
            m12: self.m12.as_(),
            m22: self.m22.as_(),
            m32: self.m32.as_(),
            m42: self.m42.as_(),
            m13: self.m13.as_(),
            m23: self.m23.as_(),
            m33: self.m33.as_(),
            m43: self.m43.as_(),
            m14: self.m14.as_(),
            m24: self.m24.as_(),
            m34: self.m34.as_(),
            m44: self.m44.as_(),
        }
    }

    #[inline]
    pub fn transpose(self) -> Self {
        Self {
            m11: self.m11,
            m21: self.m12,
            m31: self.m13,
            m41: self.m14,
            m12: self.m21,
            m22: self.m22,
            m32: self.m23,
            m42: self.m24,
            m13: self.m31,
            m23: self.m32,
            m33: self.m33,
            m43: self.m34,
            m14: self.m41,
            m24: self.m42,
            m34: self.m43,
            m44: self.m44,
        }
    }
}

impl<E: Zero + One> Mat4x4<E> {
    /// Create a new translation matrix
    ///
    /// Translation values are placed at [Mat4x4::m14], [Mat4x4::m24] and [Mat4x4::m34] for X, Y and Z
    /// respectively.
    #[inline]
    pub fn translate(vec: impl Into<Vec3<E>>) -> Self {
        let Vec3 { x, y, z } = vec.into();

        Self {
            m11: E::one(),
            m21: E::zero(),
            m31: E::zero(),
            m41: E::zero(),
            m12: E::zero(),
            m22: E::one(),
            m32: E::zero(),
            m42: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: E::one(),
            m43: E::zero(),
            m14: x,
            m24: y,
            m34: z,
            m44: E::one(),
        }
    }

    /// Create a new scale matrix
    ///
    /// The new scale matrix is created from 3D vector, which scale the first 3 axes: X, Y and Z. The W axis
    /// remains scaled at 100%.
    #[inline]
    pub fn scale(vec: impl Into<Vec3<E>>) -> Self {
        let Vec3 { x, y, z } = vec.into();

        Self {
            m11: x,
            m21: E::zero(),
            m31: E::zero(),
            m41: E::zero(),
            m12: E::zero(),
            m22: y,
            m32: E::zero(),
            m42: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: z,
            m43: E::zero(),
            m14: E::zero(),
            m24: E::zero(),
            m34: E::zero(),
            m44: E::one(),
        }
    }
}

impl<E: Zero> Mat4x4<E> {
    /// Create a new scale matrix
    ///
    /// The new scale matrix is created from 4D vector, which scale all 4 axes.
    #[inline]
    pub fn scale4(vec: impl Into<Vec4<E>>) -> Self {
        let Vec4 { x, y, z, w } = vec.into();

        Self {
            m11: x,
            m21: E::zero(),
            m31: E::zero(),
            m41: E::zero(),
            m12: E::zero(),
            m22: y,
            m32: E::zero(),
            m42: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: z,
            m43: E::zero(),
            m14: E::zero(),
            m24: E::zero(),
            m34: E::zero(),
            m44: w,
        }
    }
}

impl<E: Float> Mat4x4<E> {
    /// Create a new rotation matrix
    ///
    /// The matrix will rotate the points along the provided axis. Note that the axis value will not be normalized when
    /// calculating.
    #[inline]
    pub fn rotate(axis: impl Into<Vec3<E>>, angle: E) -> Self {
        let Vec3 { x, y, z } = axis.into();
        let s = angle.sin();
        let c = angle.cos();
        let t = E::one() - c;

        Self {
            m11: x * x * t + c,
            m21: x * y * t + z * s,
            m31: x * z * t - y * s,
            m41: E::zero(),
            m12: y * x * t - z * s,
            m22: y * y * t + c,
            m32: y * z * t + x * s,
            m42: E::zero(),
            m13: z * x * t + y * s,
            m23: z * y * t - x * s,
            m33: z * z * t + c,
            m43: E::zero(),
            m14: E::zero(),
            m24: E::zero(),
            m34: E::zero(),
            m44: E::one(),
        }
    }
}

impl<E> Mul for Mat4x4<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            m11: self.m11 * rhs.m11 + self.m12 * rhs.m21 + self.m13 * rhs.m31 + self.m14 * rhs.m41,
            m21: self.m21 * rhs.m11 + self.m22 * rhs.m21 + self.m23 * rhs.m31 + self.m24 * rhs.m41,
            m31: self.m31 * rhs.m11 + self.m32 * rhs.m21 + self.m33 * rhs.m31 + self.m34 * rhs.m41,
            m41: self.m41 * rhs.m11 + self.m42 * rhs.m21 + self.m43 * rhs.m31 + self.m44 * rhs.m41,

            m12: self.m11 * rhs.m12 + self.m12 * rhs.m22 + self.m13 * rhs.m32 + self.m14 * rhs.m42,
            m22: self.m21 * rhs.m12 + self.m22 * rhs.m22 + self.m23 * rhs.m32 + self.m24 * rhs.m42,
            m32: self.m31 * rhs.m12 + self.m32 * rhs.m22 + self.m33 * rhs.m32 + self.m34 * rhs.m42,
            m42: self.m41 * rhs.m12 + self.m42 * rhs.m22 + self.m43 * rhs.m32 + self.m44 * rhs.m42,

            m13: self.m11 * rhs.m13 + self.m12 * rhs.m23 + self.m13 * rhs.m33 + self.m14 * rhs.m43,
            m23: self.m21 * rhs.m13 + self.m22 * rhs.m23 + self.m23 * rhs.m33 + self.m24 * rhs.m43,
            m33: self.m31 * rhs.m13 + self.m32 * rhs.m23 + self.m33 * rhs.m33 + self.m34 * rhs.m43,
            m43: self.m41 * rhs.m13 + self.m42 * rhs.m23 + self.m43 * rhs.m33 + self.m44 * rhs.m43,

            m14: self.m11 * rhs.m14 + self.m12 * rhs.m24 + self.m13 * rhs.m34 + self.m14 * rhs.m44,
            m24: self.m21 * rhs.m14 + self.m22 * rhs.m24 + self.m23 * rhs.m34 + self.m24 * rhs.m44,
            m34: self.m31 * rhs.m14 + self.m32 * rhs.m24 + self.m33 * rhs.m34 + self.m34 * rhs.m44,
            m44: self.m41 * rhs.m14 + self.m42 * rhs.m24 + self.m43 * rhs.m34 + self.m44 * rhs.m44,
        }
    }
}

impl<E> Mat4x4<E>
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    /// Solve linear algebra system
    #[inline]
    pub fn solve(&self, right: impl Into<Vec4<E>>) -> Vec4<E> {
        let right = right.into();
        let [x, y, z, w] = solve_lu(
            &[
                [self.m11, self.m12, self.m13, self.m14],
                [self.m21, self.m22, self.m23, self.m24],
                [self.m31, self.m32, self.m33, self.m34],
                [self.m41, self.m42, self.m43, self.m44],
            ],
            &[right.x, right.y, right.z, right.w],
        );
        Vec4 { x, y, z, w }
    }
}

impl<E> Mul<Vec4<E>> for Mat4x4<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Vec4<E>;

    #[inline]
    fn mul(self, rhs: Vec4<E>) -> Self::Output {
        let Vec4 { x, y, z, w } = rhs;

        Vec4::<E> {
            x: x * self.m11 + y * self.m12 + z * self.m13 + w * self.m14,
            y: x * self.m21 + y * self.m22 + z * self.m23 + w * self.m24,
            z: x * self.m31 + y * self.m32 + z * self.m33 + w * self.m34,
            w: x * self.m41 + y * self.m42 + z * self.m43 + w * self.m44,
        }
    }
}

impl<E> Mul<Mat4x4<E>> for Vec4<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Vec4<E>;

    fn mul(self, rhs: Mat4x4<E>) -> Self::Output {
        let Vec4 { x, y, z, w } = self;

        Vec4::<E> {
            x: x * rhs.m11 + y * rhs.m21 + z * rhs.m31 + w * rhs.m41,
            y: x * rhs.m12 + y * rhs.m22 + z * rhs.m32 + w * rhs.m42,
            z: x * rhs.m13 + y * rhs.m23 + z * rhs.m33 + w * rhs.m43,
            w: x * rhs.m14 + y * rhs.m24 + z * rhs.m34 + w * rhs.m44,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mat3x3<E> {
    pub m11: E,
    pub m21: E,
    pub m31: E,
    pub m12: E,
    pub m22: E,
    pub m32: E,
    pub m13: E,
    pub m23: E,
    pub m33: E,
}

impl<E: Zero + One> Default for Mat3x3<E> {
    #[inline]
    fn default() -> Self {
        Self {
            m11: E::one(),
            m21: E::zero(),
            m31: E::zero(),
            m12: E::zero(),
            m22: E::one(),
            m32: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: E::one(),
        }
    }
}

impl<E> Mat3x3<E> {
    /// Cast all elements matrix to other primitive type
    #[inline]
    pub fn as_<T>(self) -> Mat3x3<T>
    where
        E: AsPrimitive<T>,
        T: 'static + Copy,
    {
        Mat3x3 {
            m11: self.m11.as_(),
            m21: self.m21.as_(),
            m31: self.m31.as_(),
            m12: self.m12.as_(),
            m22: self.m22.as_(),
            m32: self.m32.as_(),
            m13: self.m13.as_(),
            m23: self.m23.as_(),
            m33: self.m33.as_(),
        }
    }

    /// Transpose the matrix
    #[inline]
    pub fn transpose(self) -> Mat3x3<E> {
        Self {
            m11: self.m11,
            m21: self.m21,
            m31: self.m31,
            m12: self.m12,
            m22: self.m22,
            m32: self.m23,
            m13: self.m13,
            m23: self.m32,
            m33: self.m33,
        }
    }
}

impl<E> From<((E, E, E), (E, E, E), (E, E, E))> for Mat3x3<E> {
    fn from(value: ((E, E, E), (E, E, E), (E, E, E))) -> Self {
        let (m1, m2, m3) = value;
        let (m11, m12, m13) = m1;
        let (m21, m22, m23) = m2;
        let (m31, m32, m33) = m3;

        Self {
            m11,
            m21,
            m31,
            m12,
            m22,
            m32,
            m13,
            m23,
            m33,
        }
    }
}

impl<E: Zero + One> Mat3x3<E> {
    /// Create a new translation matrix
    ///
    /// Translation values are placed at [Mat3x3::m13] and [Mat3x3::m23] for X and Z respectively.
    #[inline]
    pub fn translate(vec: impl Into<Vec2<E>>) -> Self {
        let Vec2 { x, y } = vec.into();

        Self {
            m11: E::one(),
            m21: E::zero(),
            m31: E::zero(),
            m12: E::zero(),
            m22: E::one(),
            m32: E::zero(),
            m13: x,
            m23: y,
            m33: E::one(),
        }
    }

    /// Create a new scale matrix
    ///
    /// The new scale matrix is created from 3D vector, which scale the first 2 axes: X and Z. The Z axis remains scaled
    /// at 100%.
    #[inline]
    pub fn scale(vec: impl Into<Vec2<E>>) -> Self {
        let Vec2 { x, y } = vec.into();

        Self {
            m11: x,
            m21: E::zero(),
            m31: E::zero(),
            m12: E::zero(),
            m22: y,
            m32: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: E::one(),
        }
    }
}

impl<E: Zero> Mat3x3<E> {
    /// Create a new scale matrix
    ///
    /// The new scale matrix is created from 3D vector, which scale all 3 axes.
    #[inline]
    pub fn scale3(vec: impl Into<Vec3<E>>) -> Self {
        let Vec3 { x, y, z } = vec.into();

        Self {
            m11: x,
            m21: E::zero(),
            m31: E::zero(),
            m12: E::zero(),
            m22: y,
            m32: E::zero(),
            m13: E::zero(),
            m23: E::zero(),
            m33: z,
        }
    }
}

impl<E: Float> Mat3x3<E> {
    /// Create a new rotation matrix
    ///
    /// The matrix will rotate the points along the provided axis. Note that the axis value will not be normalized when
    /// calculating.
    #[inline]
    pub fn rotate(axis: impl Into<Vec3<E>>, angle: E) -> Self {
        let Vec3 { x, y, z } = axis.into();
        let s = angle.sin();
        let c = angle.cos();
        let t = E::one() - c;

        Self {
            m11: x * x * t + c,
            m21: x * y * t + z * s,
            m31: x * z * t - y * s,
            m12: y * x * t - z * s,
            m22: y * y * t + c,
            m32: y * z * t + x * s,
            m13: z * x * t + y * s,
            m23: z * y * t - x * s,
            m33: z * z * t + c,
        }
    }
}

impl<E> Mul for Mat3x3<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            m11: self.m11 * rhs.m11 + self.m12 * rhs.m21 + self.m13 * rhs.m31,
            m21: self.m21 * rhs.m11 + self.m22 * rhs.m21 + self.m23 * rhs.m31,
            m31: self.m31 * rhs.m11 + self.m32 * rhs.m21 + self.m33 * rhs.m31,

            m12: self.m11 * rhs.m12 + self.m12 * rhs.m22 + self.m13 * rhs.m32,
            m22: self.m21 * rhs.m12 + self.m22 * rhs.m22 + self.m23 * rhs.m32,
            m32: self.m31 * rhs.m12 + self.m32 * rhs.m22 + self.m33 * rhs.m32,

            m13: self.m11 * rhs.m13 + self.m12 * rhs.m23 + self.m13 * rhs.m33,
            m23: self.m21 * rhs.m13 + self.m22 * rhs.m23 + self.m23 * rhs.m33,
            m33: self.m31 * rhs.m13 + self.m32 * rhs.m23 + self.m33 * rhs.m33,
        }
    }
}

impl<E> Mat3x3<E>
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    /// Solve linear algebra system
    #[inline]
    pub fn solve(&self, right: impl Into<Vec3<E>>) -> Vec3<E> {
        let right = right.into();
        let [x, y, z] = solve_lu(
            &[
                [self.m11, self.m12, self.m13],
                [self.m21, self.m22, self.m23],
                [self.m31, self.m32, self.m33],
            ],
            &[right.x, right.y, right.z],
        );
        Vec3 { x, y, z }
    }
}

impl<E> Mul<Vec3<E>> for Mat3x3<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Vec3<E>;

    #[inline]
    fn mul(self, rhs: Vec3<E>) -> Self::Output {
        let Vec3 { x, y, z } = rhs;

        Vec3::<E> {
            x: x * self.m11 + y * self.m12 + z * self.m13,
            y: x * self.m21 + y * self.m22 + z * self.m23,
            z: x * self.m31 + y * self.m32 + z * self.m33,
        }
    }
}

impl<E> Mul<Mat3x3<E>> for Vec3<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Vec3<E>;

    fn mul(self, rhs: Mat3x3<E>) -> Self::Output {
        let Vec3 { x, y, z } = self;

        Vec3::<E> {
            x: x * rhs.m11 + y * rhs.m21 + z * rhs.m31,
            y: x * rhs.m12 + y * rhs.m22 + z * rhs.m32,
            z: x * rhs.m13 + y * rhs.m23 + z * rhs.m33,
        }
    }
}

macro_rules! impl_const_identity {
    ($vtype:ty, $zero:expr, $one:expr) => {
        impl Mat4x4<$vtype> {
            /// Identity matrix as constant
            pub const IDENTITY: Self = Self {
                m11: $one,
                m12: $zero,
                m13: $zero,
                m14: $zero,
                m21: $zero,
                m22: $one,
                m23: $zero,
                m24: $zero,
                m31: $zero,
                m32: $zero,
                m33: $one,
                m34: $zero,
                m41: $zero,
                m42: $zero,
                m43: $zero,
                m44: $one,
            };
        }

        impl Mat3x3<$vtype> {
            /// Identity matrix as constant
            pub const IDENTITY: Self = Self {
                m11: $one,
                m12: $zero,
                m13: $zero,
                m21: $zero,
                m22: $one,
                m23: $zero,
                m31: $zero,
                m32: $zero,
                m33: $one,
            };
        }
    };
}

impl_const_identity!(bool, false, true);
impl_const_identity!(i8, 0, 1);
impl_const_identity!(i16, 0, 1);
impl_const_identity!(i32, 0, 1);
impl_const_identity!(i64, 0, 1);
impl_const_identity!(i128, 0, 1);
impl_const_identity!(isize, 0, 1);
impl_const_identity!(u8, 0, 1);
impl_const_identity!(u16, 0, 1);
impl_const_identity!(u32, 0, 1);
impl_const_identity!(u64, 0, 1);
impl_const_identity!(u128, 0, 1);
impl_const_identity!(usize, 0, 1);
impl_const_identity!(f32, 0.0, 1.0);
impl_const_identity!(f64, 0.0, 1.0);

#[cfg(feature = "unstable")]
impl_const_identity!(f16);

#[cfg(feature = "unstable")]
impl_const_identity!(f128);

#[cfg(test)]
mod tests {
    use crate::{
        matrix::{Mat3x3, Mat4x4},
        vector::{Vec3, Vec4},
    };

    #[test]
    fn matrix_vector_mul_4x4_test() {
        let m: Mat4x4<i32> = (
            (1, 2, 3, 4),
            (5, 6, 7, 8),
            (9, 10, 11, 12),
            (13, 14, 15, 16),
        )
            .into();
        let v: Vec4<i32> = (1, 2, 3, 4).into();
        assert_eq!((90, 100, 110, 120), (v * m).into());
        assert_eq!((30, 70, 110, 150), (m * v).into());
    }

    #[test]
    fn matrix_matrix_mul_4x4_test() {
        let m1: Mat4x4<i32> = (
            (1, 2, 3, 4),
            (5, 6, 7, 8),
            (9, 10, 11, 12),
            (13, 14, 15, 16),
        )
            .into();
        let m2: Mat4x4<i32> = (
            (17, 18, 19, 20),
            (21, 22, 23, 24),
            (25, 26, 27, 28),
            (29, 30, 31, 32),
        )
            .into();
        let m1m2: Mat4x4<i32> = (
            (250, 260, 270, 280),
            (618, 644, 670, 696),
            (986, 1028, 1070, 1112),
            (1354, 1412, 1470, 1528),
        )
            .into();
        let m2m1: Mat4x4<i32> = (
            (538, 612, 686, 760),
            (650, 740, 830, 920),
            (762, 868, 974, 1080),
            (874, 996, 1118, 1240),
        )
            .into();
        assert_eq!(m1m2, m1 * m2);
        assert_eq!(m2m1, m2 * m1);
    }

    #[test]
    fn matrix_vector_mul_3x3_test() {
        let m: Mat3x3<i32> = ((1, 2, 3), (4, 5, 6), (7, 8, 9)).into();
        let v: Vec3<i32> = (1, 2, 3).into();
        assert_eq!((30, 36, 42), (v * m).into());
        assert_eq!((14, 32, 50), (m * v).into());
    }

    #[test]
    fn matrix_solve_mul_3x3_test() {
        let m: Mat3x3<i32> = ((1, -2, 3), (2, -3, 5), (-3, 7, -9)).into();
        let x: Vec3<i32> = (1, 2, 3).into();
        let y = m * x;
        assert_eq!(x, m.solve(y));
    }

    #[test]
    fn matrix_matrix_mul_3x3_test() {
        let m1: Mat3x3<i32> = ((1, 2, 3), (4, 5, 6), (7, 8, 9)).into();
        let m2: Mat3x3<i32> = ((10, 11, 12), (13, 14, 15), (16, 17, 18)).into();
        let m1m2: Mat3x3<i32> = ((84, 90, 96), (201, 216, 231), (318, 342, 366)).into();
        let m2m1: Mat3x3<i32> = ((138, 171, 204), (174, 216, 258), (210, 261, 312)).into();
        assert_eq!(m1m2, m1 * m2);
        assert_eq!(m2m1, m2 * m1);
    }
}
