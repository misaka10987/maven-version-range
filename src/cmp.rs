use std::cmp::Ordering;

use crate::MavenVersionRange;

impl MavenVersionRange {
    /// Whether a given version matches this range.
    ///
    /// This equal to calling [`Self::matches_by`] with `str::cmp` as the ordering function.
    /// Note that `str::cmp` gives lexicographical ordering, which may not be intended.
    ///
    /// See [`Self::matches_by`] for more details.
    pub fn matches(&self, version: &str) -> bool {
        self.matches_by(&mut str::cmp, version)
    }

    /// Whether a given version matches this range according to the specified ordering function.
    ///
    /// Note that semantics of the version range is based on [Enforcer Version Range Specification](https://maven.apache.org/enforcer/enforcer-rules/versionRanges.html),
    /// where soft version requirements, e.g. `1.0`, means `>=1.0`, instead of unbounded.
    /// For standard semantics, use [`Self::soft_matches_by`].
    pub fn matches_by(
        &self,
        compare: &mut impl FnMut(&str, &str) -> Ordering,
        version: &str,
    ) -> bool {
        match self {
            MavenVersionRange::Soft(v) => compare(version, v).is_ge(),
            MavenVersionRange::Exact(v) => compare(version, v).is_eq(),
            MavenVersionRange::LE(v) => compare(version, v).is_le(),
            MavenVersionRange::LT(v) => compare(version, v).is_lt(),
            MavenVersionRange::GE(v) => compare(version, v).is_ge(),
            MavenVersionRange::GT(v) => compare(version, v).is_gt(),
            MavenVersionRange::NE(v) => compare(version, v).is_ne(),
            MavenVersionRange::Open(l, r) => {
                compare(version, l).is_gt() && compare(version, r).is_lt()
            }
            MavenVersionRange::Closed(l, r) => {
                compare(version, l).is_ge() && compare(version, r).is_le()
            }
            MavenVersionRange::Multiple(rng) => {
                rng.iter().any(|rng| rng.matches_by(compare, version))
            }
            MavenVersionRange::LowerLimit(l, r) => {
                compare(version, l).is_ge() && compare(version, r).is_lt()
            }
        }
    }

    /// Whether a given version matches this range.
    ///
    /// This equal to calling [`Self::soft_matches_by`] with `str::cmp` as the ordering function.
    /// Note that `str::cmp` gives lexicographical ordering, which may not be intended.
    ///
    /// See [`Self::soft_matches_by`] for more details.
    pub fn soft_matches(&self, version: &str) -> bool {
        self.soft_matches_by(&mut str::cmp, version)
    }

    /// Whether a given version matches this range according to the specified ordering function.
    pub fn soft_matches_by(
        &self,
        compare: &mut impl FnMut(&str, &str) -> Ordering,
        version: &str,
    ) -> bool {
        match self {
            MavenVersionRange::Soft(_) => true,
            MavenVersionRange::Exact(v) => compare(version, v).is_eq(),
            MavenVersionRange::LE(v) => compare(version, v).is_le(),
            MavenVersionRange::LT(v) => compare(version, v).is_lt(),
            MavenVersionRange::GE(v) => compare(version, v).is_ge(),
            MavenVersionRange::GT(v) => compare(version, v).is_gt(),
            MavenVersionRange::NE(v) => compare(version, v).is_ne(),
            MavenVersionRange::Open(l, r) => {
                compare(version, l).is_gt() && compare(version, r).is_lt()
            }
            MavenVersionRange::Closed(l, r) => {
                compare(version, l).is_ge() && compare(version, r).is_le()
            }
            MavenVersionRange::Multiple(rng) => {
                rng.iter().any(|rng| rng.matches_by(compare, version))
            }
            MavenVersionRange::LowerLimit(l, r) => {
                compare(version, l).is_ge() && compare(version, r).is_lt()
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::MavenVersionRange;

    #[test]
    fn lexicographical() {
        // each element is a 3-tuple of (range, matching versions, non-matching versions)
        let data = vec![
            ("1.0", vec!["1.0", "1.1"], vec!["0.1"]),
            ("[1.0]", vec!["1.0"], vec!["0.1", "1.1"]),
            ("(,1.0]", vec!["0.1", "1.0"], vec!["1.1"]),
            ("(,1.0)", vec!["0.1"], vec!["1.0", "1.1"]),
            ("[1.0,)", vec!["1.0", "1.1"], vec!["0.1"]),
            ("(1.0,)", vec!["1.1"], vec!["0.1", "1.0"]),
            ("(1.0,2.0)", vec!["1.1"], vec!["0.1", "1.0", "2.0"]),
            ("[1.0,2.0]", vec!["1.0", "1.1", "2.0"], vec!["0.1", "2.1"]),
            ("(,1.0],[1.2,)", vec!["0.1", "1.0", "1.2"], vec!["1.1"]),
            ("(,1.1),(1.1,)", vec!["0.1", "1.2"], vec!["1.1"]),
            ("[1.0,2.0)", vec!["1.0", "1.1"], vec!["0.1", "2.0"]),
        ];

        for (rng, include, exclude) in data {
            eprintln!("Testing range {rng}");

            let rng = rng.parse::<MavenVersionRange>().unwrap();

            assert!(include.iter().all(|v| rng.matches(v)));
            assert!(exclude.iter().all(|v| !rng.matches(v)));
        }
    }

    #[test]
    fn soft() {
        let rng = "1.0".parse::<MavenVersionRange>().unwrap();

        eprintln!("Testing range {rng}");

        assert!(["0.1", "1.0", "1.1"].iter().all(|v| rng.soft_matches(v)));
    }
}
