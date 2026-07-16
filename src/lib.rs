mod cmp;
mod parse;
#[cfg(feature = "semver")]
mod semver;

/// A [Maven Version Range](https://maven.apache.org/pom.html#Dependency_Version_Requirement_Specification).
///
/// # Examples
///
/// ```
/// use maven_version_range::MavenVersionRange;
///
/// let range = "[1.0,2.0)".parse::<MavenVersionRange>().unwrap();
///
/// assert_eq!(range, MavenVersionRange::LowerLimit("1.0".into(), "2.0".into()));
/// assert_eq!(range.to_string(), "[1.0,2.0)");
///
/// assert!(range.matches("1.0"));
/// assert!(range.matches("1.1"));
/// assert!(!range.matches("2.0"));
///
/// ```
///
/// Interoperation with [`semver`](https://crates.io/crates/semver):
///
/// ```
/// use maven_version_range::MavenVersionRange;
/// use semver::VersionReq;
///
/// let range = "[1.0,2.0)".parse::<MavenVersionRange>().unwrap();
///
/// assert_eq!(VersionReq::try_from(range).unwrap(), ">=1.0, <2.0".parse().unwrap());
/// ```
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
