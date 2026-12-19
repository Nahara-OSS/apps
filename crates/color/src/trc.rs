use std::{error::Error, fmt::Display, ops::RangeInclusive};

/// Transfer function
///
/// A transfer function is a reversible function that maps between non-linear and linear values. Linear values are
/// commonly used to perform linear algebra operations (such as matrix multiplication). Unlike the functions defined
/// in ICC v4 specification, the functions in here are unbounded, which means input and output values can go outside the
/// `[0; 1]` range, which is particularly useful for color spaces like Oklab.
pub enum TransferFn {
    /// Identity (linear) transfer function
    Identity,

    /// Gamma transfer function
    ///
    /// # Specialized path
    ///
    /// - If the gamma is exactly `1.00`, the implementation will pass value as-is (which can handle negatives);
    /// - If the gamma is exactly `2.00`, the implementation will use `x * x` and `sqrt(y)`;
    /// - If the gamma is exactly `3.00`, the implementation will use `x * x * x` and `cbrt(y)` (which can handle
    ///   negatives).
    Gamma(f32),

    /// 1D lookup table as transfer function
    Lookup(LookupTransferFn),

    /// Parametric curve type 3
    Type3(TransferFnType3),
}

impl TransferFn {
    /// Convert value from non-linear to linear
    pub fn to_linear(&self, x: f32) -> f32 {
        match self {
            Self::Identity => x,
            Self::Gamma(g) => x.signum() * x.abs().powf(*g),
            Self::Lookup(lut) => lut.to_linear(x),
            Self::Type3(f) => f.to_linear(x),
        }
    }

    /// Convert value from linear to non-linear
    pub fn from_linear(&self, y: f32) -> f32 {
        match self {
            Self::Identity => y,
            Self::Gamma(g) => y.signum() * y.abs().powf(1.0 / *g),
            Self::Lookup(lut) => lut.from_linear(y),
            Self::Type3(f) => f.from_linear(y),
        }
    }
}

pub struct LookupTransferFn {
    range: RangeInclusive<f32>,
    table: Vec<f32>,
}

impl LookupTransferFn {
    /// Try creating a new 1D lookup table for transfer function
    pub fn try_new(
        range: RangeInclusive<f32>,
        table: Vec<f32>,
    ) -> Result<Self, LookupTransferFnError> {
        match (range, table) {
            (range, _) if range.start() >= range.end() => Err(LookupTransferFnError::InvalidRange),
            (_, table) if table.len() < 2 => Err(LookupTransferFnError::InvalidTable),
            (_, table) if !table.is_sorted() => Err(LookupTransferFnError::UnsortedTable),
            (range, table) => Ok(Self { range, table }),
        }
    }

    pub fn range(&self) -> &RangeInclusive<f32> {
        &self.range
    }

    pub fn table(&self) -> &Vec<f32> {
        &self.table
    }

    // from here, we can safely make these assumptions (as anything break these assumptions are catched in `try_new`):
    // - range start will always lower than end
    // - table have at least 2 elements
    // - table is sorted in monotonically increasing order

    pub fn to_linear(&self, x: f32) -> f32 {
        let nx = (x - self.range.start()) / (self.range.end() - self.range.start());
        let nx = nx.clamp(0.0, 1.0);
        let ix = nx * (self.table.len() - 1) as f32;
        let p = ix.fract();
        let i = ix as usize;

        if i >= self.table.len() - 1 {
            *self.table.last().expect("table have 2+ elements")
        } else {
            let a = self.table[i];
            let b = self.table[i + 1];
            a * (1.0 - p) + b * p
        }
    }

    pub fn from_linear(&self, y: f32) -> f32 {
        match self.table.binary_search_by(|ty| ty.total_cmp(&y)) {
            Ok(i) => {
                let nx = i as f32 / (self.table.len() - 1) as f32;
                nx * (self.range.end() - self.range.start()) + self.range.start()
            }
            Err(i) if i == 0 => *self.range.start(),
            Err(i) if i >= self.table.len() => *self.range.end(),
            Err(i) => {
                let a = self.table[i - 1];
                let b = self.table[i];
                let p = (y - a) / (b - a);
                let nx = (i as f32 - p) / (self.table.len() - 1) as f32;
                nx * (self.range.end() - self.range.start()) + self.range.start()
            }
        }
    }
}

#[derive(Debug)]
pub enum LookupTransferFnError {
    /// Value range is illegal (start is greater than or equals to end)
    InvalidRange,

    /// Lookup table values have less than 2 elements
    InvalidTable,

    /// Values in lookup table aren't arranged in increasing order
    UnsortedTable,
}

impl Error for LookupTransferFnError {}

impl Display for LookupTransferFnError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidRange => write!(f, "Value range for X is illegal"),
            Self::InvalidTable => write!(f, "Lookup table have less than 2 elements"),
            Self::UnsortedTable => write!(f, "Lookup table is not sorted in increasing order"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TransferFnType3 {
    pub g: f32,
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

impl TransferFnType3 {
    #[inline]
    pub fn to_linear(&self, x: f32) -> f32 {
        if x >= self.d {
            let z = self.a * x + self.b;
            z.signum() * z.abs().powf(self.g)
        } else {
            self.c * x
        }
    }

    #[inline]
    pub fn from_linear(&self, y: f32) -> f32 {
        if y >= self.c * self.d {
            let z = y.signum() * y.abs().powf(1.0 / self.g);
            (z - self.b) / self.a
        } else {
            y / self.c
        }
    }

    /// Generatel WESL module
    ///
    /// The generated module contains the following items:
    ///
    /// ```plain
    /// // Scalar
    /// public fn toLinear(x: f32) -> f32;
    /// public fn fromLinear(y: f32) -> f32;
    /// 
    /// // Vector
    /// public fn toLinearVec3f(x: vec3f) -> vec3f;
    /// public fn fromLinearVec3f(y: vec3f) -> vec3f;
    /// ```
    #[cfg(feature = "wesl")]
    #[inline]
    pub fn generate_wesl(&self) -> wesl::syntax::TranslationUnit {
        use std::str::FromStr;

        wesl::syntax::TranslationUnit::from_str(
            format!(
                "
                const G = {};
                const A = {};
                const B = {};
                const C = {};
                const D = {};

                public fn toLinear(x: f32) -> f32 {{
                    let f = C * x;
                    let z = A * x + B;
                    let t = sign(z) * pow(abs(z), G);
                    return select(f, t, x >= D);
                }}

                public fn fromLinear(y: f32) -> f32 {{
                    let f = y / C;
                    let z = sign(y) * pow(abs(y), 1.0 / G);
                    let t = (z - B) / A;
                    return select(f, t, y >= C * D);
                }}

                public fn toLinearVec3f(x: vec3f) -> vec3f {{
                    let f = C * x;
                    let z = A * x + B;
                    let t = sign(z) * pow(abs(z), vec3f(G));
                    return select(f, t, x >= vec3f(D));
                }}

                public fn fromLinearVec3f(y: vec3f) -> vec3f {{
                    let f = y / C;
                    let z = sign(y) * pow(abs(y), 1.0 / vec3f(G));
                    let t = (z - B) / A;
                    return select(f, t, y >= vec3f(C * D));
                }}
                ",
                self.g, self.a, self.b, self.c, self.d
            )
            .as_str(),
        )
        .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::trc::LookupTransferFn;

    #[test]
    fn lut_test() {
        let lut = LookupTransferFn::try_new(-1.0..=1.0, vec![0.0, 0.4, 1.0]).unwrap();

        // forward cases
        assert_eq!(0.0, lut.to_linear(-2.0));
        assert_eq!(0.0, lut.to_linear(-1.0));
        assert_eq!(0.2, lut.to_linear(-0.5));
        assert_eq!(0.4, lut.to_linear(0.0));
        assert_eq!(0.7, lut.to_linear(0.5));
        assert_eq!(1.0, lut.to_linear(1.0));
        assert_eq!(1.0, lut.to_linear(2.0));

        // backward cases
        assert_eq!(-1.0, lut.from_linear(-1.0));
        assert_eq!(-1.0, lut.from_linear(0.0));
        assert_eq!(-0.5, lut.from_linear(0.2));
        assert_eq!(0.0, lut.from_linear(0.4));
        assert_eq!(0.5, lut.from_linear(0.7));
        assert_eq!(1.0, lut.from_linear(1.0));
        assert_eq!(1.0, lut.from_linear(2.0));
    }
}
