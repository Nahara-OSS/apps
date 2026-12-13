//! Linear algebra operations

use std::ops::{Add, Div, Mul, Sub};

use num_traits::Zero;

/// Linear interpolating values in the slice
///
/// If the architecture is supported, the architecture-specific SIMD path will be used.
///
/// # Panics
///
/// Panics when the length of input or output arrays have mismatched length.
#[inline]
pub fn lerp_slice_f32(a: &[f32], b: &[f32], ratio: f32, out: &mut [f32]) {
    assert!(
        a.len() == b.len() && a.len() == out.len(),
        "Either A, B or output slice have mismatched length"
    );

    for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
        *out = a * (1.0 - ratio) + b * ratio;
    }
}

/// Find LU decomposition of a matrix
///
/// The final matrix consists of lower triangle and upper triangle combined into a single square matrix.
pub fn lu_decomp<const N: usize, E>(mat: &[[E; N]; N]) -> [[E; N]; N]
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    let mut lu = [[E::zero(); N]; N];

    for i in 0..N {
        for j in i..N {
            let mut sum = E::zero();

            for k in 0..i {
                sum = sum + lu[i][k] * lu[k][j];
            }

            lu[i][j] = mat[i][j] - sum;
        }

        for j in (i + 1)..N {
            let mut sum = E::zero();

            for k in 0..i {
                sum = sum + lu[j][k] * lu[k][i];
            }

            lu[j][i] = (mat[j][i] - sum) / lu[i][i];
        }
    }

    lu
}

/// Solve linear algebra system using LU decomposition
///
/// Solves for `y` in `y = M * x`, where `M` is the matrix, `x` and `y` are vectors.
pub fn solve_lu<const N: usize, E>(mat: &[[E; N]; N], y: &[E; N]) -> [E; N]
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    let lu = lu_decomp(mat);
    let a = solve_lower_triangular(&lu, y);
    let x = solve_upper_triangular(&lu, &a);
    x
}

fn solve_lower_triangular<const N: usize, E>(lu: &[[E; N]; N], y: &[E; N]) -> [E; N]
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    let mut x = [E::zero(); N];

    for i in 0..N {
        let mut sum = E::zero();

        for j in 0..i {
            sum = sum + lu[i][j] * x[j];
        }

        x[i] = y[i] - sum;
    }

    x
}

fn solve_upper_triangular<const N: usize, E>(lu: &[[E; N]; N], y: &[E; N]) -> [E; N]
where
    E: Zero + Add<Output = E> + Sub<Output = E> + Mul<Output = E> + Div<Output = E> + Copy,
{
    let mut x = [E::zero(); N];

    for i in 0..N {
        let mut sum = E::zero();

        for j in 0..i {
            sum = sum + lu[N - i - 1][N - j - 1] * x[N - j - 1];
        }

        x[N - i - 1] = (y[N - i - 1] - sum) / lu[N - i - 1][N - i - 1];
    }

    x
}

#[cfg(test)]
mod tests {
    use crate::linear::{
        lerp_slice_f32, lu_decomp, solve_lower_triangular, solve_upper_triangular,
    };

    #[test]
    fn lerp_slice_f32_test() {
        let a = [1.0, 2.0, 3.0, 4.0, 5.0];
        let b = [5.0, 4.0, 3.0, 2.0, 1.0];
        let mut c = [0.0; 4];
        let expected = [3.0; 4];
        lerp_slice_f32(&a, &b, 0.5, &mut c);
        assert_eq!(expected, c);
    }

    #[test]
    fn lu_2x2_test() {
        let lu = lu_decomp(&[[1, 2], [3, 4]]);
        assert_eq!([[1, 2], [3, -2]], lu);

        let aux = solve_lower_triangular(&lu, &[17, 39]);
        let x = solve_upper_triangular(&lu, &aux);
        assert_eq!([5, 6], x);
    }

    #[test]
    fn lu_3x3_test() {
        let lu = lu_decomp(&[[1, 2, 3], [4, 5, 6], [7, 8, 9]]);
        assert_eq!([[1, 2, 3], [4, -3, -6], [7, 2, 0]], lu);
    }
}
