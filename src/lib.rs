mod cmp;
mod parse;
#[cfg(feature = "semver")]
mod semver;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MavenVersionRange {
    /// Soft requirement, or "suggested version".
    Soft(String),

    /// Exactly equal to.
    Exact(String),

    /// Less than or equal to.
    LE(String),

    /// Strictly less than.
    LT(String),

    /// Greater than or equal to.
    GE(String),

    /// Strictly greater than.
    GT(String),

    /// Not equal to.
    NE(String),

    /// Open interval.
    Open(String, String),

    /// Closed interval.
    Closed(String, String),

    /// Disjoint union of multiple sets.
    Multiple(Vec<MavenVersionRange>),

    /// Intervals of the form $[a, b)$.
    LowerLimit(String, String),
}
