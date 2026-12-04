pub struct Theme<T> {
    /// Normal colors
    pub normal: Colors<T>,

    /// Colors for info items
    pub info: Colors<T>,

    /// Colors for warning items
    pub warn: Colors<T>,

    /// Colors for error items
    pub err: Colors<T>,
}

pub struct Colors<T> {
    /// Main background color
    pub background: T,

    /// Primary foreground color.
    pub primary: T,

    /// Secondary foreground color
    pub secondary: T,

    /// Leveled border colors
    pub border: Multilevel<T>,

    /// Leveled container colors
    pub container: Multilevel<T>,
}

pub struct Multilevel<T> {
    /// Low/bottom color level
    pub lo: T,

    /// Medium/middle color level
    pub md: T,

    /// High color level
    pub hi: T,
}
