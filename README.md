# maven-version-range

Library for Maven Version Range Standard.

## Usage

```rust
use maven_version_range::MavenVersionRange;

let range = "[1.0,2.0)".parse::<MavenVersionRange>().unwrap();

assert_eq!(range, MavenVersionRange::LowerLimit("1.0".into(), "2.0".into()));
assert_eq!(range.to_string(), "[1.0,2.0)");

assert!(range.matches("1.0"));
assert!(range.matches("1.1"));
assert!(!range.matches("2.0"));
```

## Features

The crate has an optional feature `semver` which controls support for interoperation with the [`semver`](https://crates.io/crates/semver) crate ( `impl TryFrom<MavenVersionRange> for VersionReq` ). It is on by default.

```rust
use maven_version_range::MavenVersionRange;
use semver::VersionReq;

let range = "[1.0,2.0)".parse::<MavenVersionRange>().unwrap();

assert_eq!(VersionReq::try_from(range).unwrap(), ">=1.0, <2.0".parse().unwrap());
```
