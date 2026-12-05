use nahara_crablib_math::vector::Vec3;

pub enum TransferFn {
    /// Identity transfer function
    ///
    /// Also known as "linear transfer function".
    Identity,

    /// Gamma transfer function
    Gamma(f32),

    /// LUT-style transfer function
    ///
    /// The curve described by this variant maps from non-linear values to linear values before mapping to profile
    /// connecting space values.
    Bin(Vec<f32>),

    /// Parametric curve type 3
    Type3 {
        g: f32,
        a: f32,
        b: f32,
        c: f32,
        d: f32,
    },
}

impl TransferFn {
    pub fn to_linear(&self, x: f32) -> f32 {
        let x = if x.is_nan() { 0.0 } else { x.clamp(0.0, 1.0) };

        match self {
            Self::Identity => x,

            Self::Gamma(g) => match g {
                2.0 => x * x,
                3.0 => x * x * x,
                _ => x.powf(*g),
            },

            Self::Type3 { g, a, b, c, d } => {
                if x >= *d {
                    let z = a * x + b;

                    match g {
                        2.0 => z * z,
                        3.0 => z * z * z,
                        _ => z.powf(*g),
                    }
                } else {
                    c * x
                }
            }

            _ => todo!(),
        }
    }

    pub fn from_linear(&self, y: f32) -> f32 {
        let y = if y.is_nan() { 0.0 } else { y.clamp(0.0, 1.0) };

        match self {
            Self::Identity => y,

            Self::Gamma(g) => match g {
                2.0 => y.sqrt(),
                3.0 => y.cbrt(),
                _ => y.powf(1.0 / g),
            },

            Self::Type3 { g, a, b, c, d } => {
                if y >= *c * *d {
                    let z = match g {
                        2.0 => y.sqrt(),
                        3.0 => y.cbrt(),
                        _ => y.powf(1.0 / g),
                    };

                    (z - b) / a
                } else {
                    y / c
                }
            }

            _ => todo!(),
        }
    }

    #[inline]
    pub fn to_linear_v3(&self, x: impl Into<Vec3<f32>>) -> Vec3<f32> {
        let Vec3 { x, y, z } = x.into();
        Vec3 {
            x: self.to_linear(x),
            y: self.to_linear(y),
            z: self.to_linear(z),
        }
    }

    #[inline]
    pub fn from_linear_v3(&self, x: impl Into<Vec3<f32>>) -> Vec3<f32> {
        let Vec3 { x, y, z } = x.into();
        Vec3 {
            x: self.from_linear(x),
            y: self.from_linear(y),
            z: self.from_linear(z),
        }
    }
}
