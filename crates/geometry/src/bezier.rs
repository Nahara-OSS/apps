use std::collections::VecDeque;

use nahara_crablib_math::vector::{Vec2, Vec3, Vec4};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuadraticBezier<V> {
    pub c0: V,
    pub c1: V,
    pub c2: V,
}

impl<V> QuadraticBezier<V> {
    pub fn new(c0: impl Into<V>, c1: impl Into<V>, c2: impl Into<V>) -> Self {
        Self {
            c0: c0.into(),
            c1: c1.into(),
            c2: c2.into(),
        }
    }
}

macro_rules! impl_quadratic_bezier_promote {
    ($vtype:ty: ($a:ident, $b:ident) => $exp:expr) => {
        impl QuadraticBezier<$vtype> {
            /// Promote this quadratic bezier into cubic bezier
            pub fn promote(&self) -> CubicBezier<$vtype> {
                fn promote_mid($a: $vtype, $b: $vtype) -> $vtype {
                    $exp
                }

                CubicBezier {
                    c0: self.c0,
                    c1: promote_mid(self.c0, self.c1),
                    c2: promote_mid(self.c2, self.c1),
                    c3: self.c2,
                }
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CubicBezier<V> {
    pub c0: V,
    pub c1: V,
    pub c2: V,
    pub c3: V,
}

impl<V> CubicBezier<V> {
    pub fn new(c0: impl Into<V>, c1: impl Into<V>, c2: impl Into<V>, c3: impl Into<V>) -> Self {
        Self {
            c0: c0.into(),
            c1: c1.into(),
            c2: c2.into(),
            c3: c3.into(),
        }
    }
}

macro_rules! impl_cubic_bezier_sample {
    ($stype:ty, $vtype:ty: ($x:ident, $y:ident, $t:ident) => $exp:expr) => {
        impl CubicBezier<$vtype> {
            /// Sample bezier at given T value
            pub fn sample(&self, t: $stype) -> $vtype {
                #[inline]
                fn lerp($x: $vtype, $y: $vtype, $t: $stype) -> $vtype {
                    $exp
                }

                let c01 = lerp(self.c0, self.c1, t);
                let c12 = lerp(self.c1, self.c2, t);
                let c23 = lerp(self.c2, self.c3, t);
                let c012 = lerp(c01, c12, t);
                let c123 = lerp(c12, c23, t);
                lerp(c012, c123, t)
            }
        }
    };
}

macro_rules! impl_cubic_bezier_2d_adaptive_iter {
    ($vtype:ty) => {
        impl CubicBezier<Vec2<$vtype>> {
            /// Adaptively sample the cubic bezier curve
            ///
            /// The iterator returned from this method always include the starting point. Use `skip(1)` to ignore the
            /// first point.
            pub fn adaptive_iter(&self, tolerance: $vtype) -> impl Iterator<Item = Vec2<$vtype>> {
                struct IteratorImpl {
                    first: Option<Vec2<$vtype>>,
                    tolerance: $vtype,
                    queue: VecDeque<(Vec2<$vtype>, Vec2<$vtype>, Vec2<$vtype>, Vec2<$vtype>)>,
                }

                impl Iterator for IteratorImpl {
                    type Item = Vec2<$vtype>;

                    fn next(&mut self) -> Option<Self::Item> {
                        if let Some(first) = self.first.take() {
                            return Some(first);
                        }

                        while let Some((c0, c1, c2, c3)) = self.queue.pop_front() {
                            let dx = c3.x - c0.x;
                            let dy = c3.y - c0.y;
                            let d1 = ((c1.x - c3.x) * dy - (c1.y - c3.y) * dx).abs();
                            let d2 = ((c2.x - c3.x) * dy - (c2.y - c3.y) * dx).abs();

                            if (d1 + d2) * (d1 + d2)
                                <= self.tolerance * self.tolerance * (dx * dx + dy * dy)
                            {
                                return Some(c3);
                            }

                            let c01: Vec2<$vtype> =
                                ((c0.x + c1.x) / 2.0, (c0.y + c1.y) / 2.0).into();
                            let c12: Vec2<$vtype> =
                                ((c1.x + c2.x) / 2.0, (c1.y + c2.y) / 2.0).into();
                            let c23: Vec2<$vtype> =
                                ((c2.x + c3.x) / 2.0, (c2.y + c3.y) / 2.0).into();
                            let c012: Vec2<$vtype> =
                                ((c01.x + c12.x) / 2.0, (c01.y + c12.y) / 2.0).into();
                            let c123: Vec2<$vtype> =
                                ((c12.x + c23.x) / 2.0, (c12.y + c23.y) / 2.0).into();
                            let c0123: Vec2<$vtype> =
                                ((c012.x + c123.x) / 2.0, (c012.y + c123.y) / 2.0).into();

                            self.queue.push_front((c0123, c123, c23, c3));
                            self.queue.push_front((c0, c01, c012, c0123));
                        }

                        None
                    }
                }

                IteratorImpl {
                    first: Some(self.c0),
                    queue: [(self.c0, self.c1, self.c2, self.c3)].into(),
                    tolerance,
                }
            }
        }
    };
}

impl_quadratic_bezier_promote!(f32: (a, b) => a + (b - a) * 2.0 / 3.0);
impl_quadratic_bezier_promote!(f64: (a, b) => a + (b - a) * 2.0 / 3.0);
impl_quadratic_bezier_promote!(Vec2<f32>: (a, b) => Vec2 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0 });
impl_quadratic_bezier_promote!(Vec3<f32>: (a, b) => Vec3 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0, z: a.z + (b.z - a.z) * 2.0 / 3.0 });
impl_quadratic_bezier_promote!(Vec4<f32>: (a, b) => Vec4 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0, z: a.z + (b.z - a.z) * 2.0 / 3.0, w: a.w + (b.w - a.w) * 2.0 / 3.0 });
impl_quadratic_bezier_promote!(Vec2<f64>: (a, b) => Vec2 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0 });
impl_quadratic_bezier_promote!(Vec3<f64>: (a, b) => Vec3 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0, z: a.z + (b.z - a.z) * 2.0 / 3.0 });
impl_quadratic_bezier_promote!(Vec4<f64>: (a, b) => Vec4 { x: a.x + (b.x - a.x) * 2.0 / 3.0, y: a.y + (b.y - a.y) * 2.0 / 3.0, z: a.z + (b.z - a.z) * 2.0 / 3.0, w: a.w + (b.w - a.w) * 2.0 / 3.0 });
impl_cubic_bezier_sample!(f32, f32: (x, y, t) => x * (1.0 - t) + y * t);
impl_cubic_bezier_sample!(f64, f64: (x, y, t) => x * (1.0 - t) + y * t);
impl_cubic_bezier_sample!(f32, Vec2<f32>: (x, y, t) => Vec2 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t });
impl_cubic_bezier_sample!(f32, Vec3<f32>: (x, y, t) => Vec3 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t, z: x.z * (1.0 - t) + y.z * t });
impl_cubic_bezier_sample!(f32, Vec4<f32>: (x, y, t) => Vec4 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t, z: x.z * (1.0 - t) + y.z * t , w: x.w * (1.0 - t) + y.w * t });
impl_cubic_bezier_sample!(f64, Vec2<f64>: (x, y, t) => Vec2 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t });
impl_cubic_bezier_sample!(f64, Vec3<f64>: (x, y, t) => Vec3 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t, z: x.z * (1.0 - t) + y.z * t });
impl_cubic_bezier_sample!(f64, Vec4<f64>: (x, y, t) => Vec4 { x: x.x * (1.0 - t) + y.x * t, y: x.y * (1.0 - t) + y.y * t, z: x.z * (1.0 - t) + y.z * t , w: x.w * (1.0 - t) + y.w * t });
impl_cubic_bezier_2d_adaptive_iter!(f32);
impl_cubic_bezier_2d_adaptive_iter!(f64);
