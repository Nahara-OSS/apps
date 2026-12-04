use std::ops::{Add, Mul};

use crate::vector::{Vec3, Vec4};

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

macro_rules! impl_mat4x4_scalar {
    ($etype:ty: $zero:expr, $one:expr) => {
        impl Default for Mat4x4<$etype> {
            #[inline]
            fn default() -> Self {
                Self {
                    m11: $one,
                    m21: $zero,
                    m31: $zero,
                    m41: $zero,
                    m12: $zero,
                    m22: $one,
                    m32: $zero,
                    m42: $zero,
                    m13: $zero,
                    m23: $zero,
                    m33: $one,
                    m43: $zero,
                    m14: $zero,
                    m24: $zero,
                    m34: $zero,
                    m44: $one,
                }
            }
        }

        impl Mat4x4<$etype> {
            /// Create a new translation matrix
            ///
            /// Translation values are placed at [Mat4x4::m14], [Mat4x4::m24] and [Mat4x4::m34] for X, Y and Z
            /// respectively.
            #[inline]
            pub fn translate(vec: impl Into<Vec3<$etype>>) -> Self {
                let Vec3 { x, y, z } = vec.into();

                Self {
                    m11: $one,
                    m21: $zero,
                    m31: $zero,
                    m41: $zero,
                    m12: $zero,
                    m22: $one,
                    m32: $zero,
                    m42: $zero,
                    m13: $zero,
                    m23: $zero,
                    m33: $one,
                    m43: $zero,
                    m14: x,
                    m24: y,
                    m34: z,
                    m44: $one,
                }
            }

            /// Create a new scale matrix
            ///
            /// The new scale matrix is created from 4D vector, which scale all 4 axes.
            #[inline]
            pub fn scale4(vec: impl Into<Vec4<$etype>>) -> Self {
                let Vec4 { x, y, z, w } = vec.into();

                Self {
                    m11: x,
                    m21: $zero,
                    m31: $zero,
                    m41: $zero,
                    m12: $zero,
                    m22: y,
                    m32: $zero,
                    m42: $zero,
                    m13: $zero,
                    m23: $zero,
                    m33: z,
                    m43: $zero,
                    m14: $zero,
                    m24: $zero,
                    m34: $zero,
                    m44: w,
                }
            }

            /// Create a new 3D scale matrix
            ///
            /// The new scale matrix is created from 3D vector, which scale the first 3 axes: X, Y and Z. The W axis
            /// remains scaled at 100%.
            #[inline]
            pub fn scale(vec: impl Into<Vec3<$etype>>) -> Self {
                let Vec3 { x, y, z } = vec.into();

                Self {
                    m11: x,
                    m21: $zero,
                    m31: $zero,
                    m41: $zero,
                    m12: $zero,
                    m22: y,
                    m32: $zero,
                    m42: $zero,
                    m13: $zero,
                    m23: $zero,
                    m33: z,
                    m43: $zero,
                    m14: $zero,
                    m24: $zero,
                    m34: $zero,
                    m44: $one,
                }
            }
        }
    };
}

macro_rules! impl_mat4x4_float {
    ($etype:ty: $zero:expr, $one:expr) => {
        impl Mat4x4<$etype> {
            /// Create a new rotation matrix
            ///
            /// The matrix will rotate the points along the provided axis. Note that the axis value will not be
            /// normalized when calculating.
            #[inline]
            pub fn rotate(axis: impl Into<Vec3<$etype>>, angle: $etype) -> Self {
                let Vec3 { x, y, z } = axis.into();
                let s = angle.sin();
                let c = angle.cos();
                let t = $one - c;

                Self {
                    m11: x * x * t + c,
                    m21: x * y * t + z * s,
                    m31: x * z * t - y * s,
                    m41: $zero,
                    m12: y * x * t - z * s,
                    m22: y * y * t + c,
                    m32: y * z * t + x * s,
                    m42: $zero,
                    m13: z * x * t + y * s,
                    m23: z * y * t - x * s,
                    m33: z * z * t + c,
                    m43: $zero,
                    m14: $zero,
                    m24: $zero,
                    m34: $zero,
                    m44: $one,
                }
            }
        }
    };
}

impl_mat4x4_scalar!(i32: 0, 1);
impl_mat4x4_scalar!(i64: 0, 1);
impl_mat4x4_scalar!(i128: 0, 1);
impl_mat4x4_scalar!(isize: 0, 1);
impl_mat4x4_scalar!(u32: 0, 1);
impl_mat4x4_scalar!(u64: 0, 1);
impl_mat4x4_scalar!(u128: 0, 1);
impl_mat4x4_scalar!(usize: 0, 1);
impl_mat4x4_scalar!(f32: 0.0, 1.0);
impl_mat4x4_scalar!(f64: 0.0, 1.0);
impl_mat4x4_float!(f32: 0.0, 1.0);
impl_mat4x4_float!(f64: 0.0, 1.0);

impl<E> Mul for Mat4x4<E>
where
    E: Add<Output = E> + Mul<Output = E> + Copy,
{
    type Output = Self;

    #[inline]
    fn mul(self, rhs: Self) -> Self::Output {
        // TODO: SIMD matrix multiplication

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

#[cfg(test)]
mod tests {
    use crate::{matrix::Mat4x4, vector::Vec4};

    #[test]
    fn mul_test() {
        let point = Vec4::<f32>::from((1.0, 0.0, 0.0, 1.0));

        // translate (-1)
        let transform = Mat4x4::<f32>::translate((-1.0, 0.0, 0.0));
        assert_eq!((0.0, 0.0, 0.0, 1.0), (transform * point).into());

        // scale (x2) -> translate (-1)
        let transform = transform * Mat4x4::<f32>::scale((2.0, 2.0, 2.0));
        assert_eq!((1.0, 0.0, 0.0, 1.0), (transform * point).into());

        // translate (+2) -> scale (x2) -> translate (-1)
        let transform = transform * Mat4x4::<f32>::translate((1.0, 0.0, 0.0));
        assert_eq!((3.0, 0.0, 0.0, 1.0), (transform * point).into());
    }
}
