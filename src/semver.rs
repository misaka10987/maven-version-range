use anyhow::bail;
use semver::VersionReq;

use crate::MavenVersionRange;

impl TryFrom<MavenVersionRange> for VersionReq {
    type Error = anyhow::Error;

    fn try_from(value: MavenVersionRange) -> Result<Self, Self::Error> {
        match value {
            MavenVersionRange::Soft(v) => Ok(format!(">={v}").parse()?),
            MavenVersionRange::Exact(v) => Ok(format!("={v}").parse()?),
            MavenVersionRange::LE(v) => Ok(format!("<={v}").parse()?),
            MavenVersionRange::LT(v) => Ok(format!("<{v}").parse()?),
            MavenVersionRange::GE(v) => Ok(format!(">={v}").parse()?),
            MavenVersionRange::GT(v) => Ok(format!(">{v}").parse()?),
            MavenVersionRange::NE(_) => bail!("does not support not-equal-to operator"),
            MavenVersionRange::Open(l, r) => Ok(format!(">{l}, <{r}").parse()?),
            MavenVersionRange::Closed(l, r) => Ok(format!(">={l}, <={r}").parse()?),
            MavenVersionRange::Multiple(_) => bail!("does not support union of intervals"),
            MavenVersionRange::LowerLimit(l, r) => Ok(format!(">={l}, <{r}").parse()?),
        }
    }
}

impl MavenVersionRange {
    pub fn version_req_soft(self) -> anyhow::Result<VersionReq> {
        match self {
            MavenVersionRange::Soft(_) => Ok(VersionReq::STAR),
            MavenVersionRange::Exact(v) => Ok(format!("={v}").parse()?),
            MavenVersionRange::LE(v) => Ok(format!("<={v}").parse()?),
            MavenVersionRange::LT(v) => Ok(format!("<{v}").parse()?),
            MavenVersionRange::GE(v) => Ok(format!(">={v}").parse()?),
            MavenVersionRange::GT(v) => Ok(format!(">{v}").parse()?),
            MavenVersionRange::NE(_) => bail!("does not support not-equal-to operator"),
            MavenVersionRange::Open(l, r) => Ok(format!(">{l}, <{r}").parse()?),
            MavenVersionRange::Closed(l, r) => Ok(format!(">={l}, <={r}").parse()?),
            MavenVersionRange::Multiple(_) => bail!("does not support union of intervals"),
            MavenVersionRange::LowerLimit(l, r) => Ok(format!(">={l}, <{r}").parse()?),
        }
    }
}
