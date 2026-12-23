//! Looks for a newer release on GitHub. Nothing is downloaded.
//!
//! The redirect of `releases/latest` is read instead of the GitHub API, whose
//! limit is shared per IP address.

use std::fmt;
use std::io;
use std::process::Command;

use super::web;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const HOST: &str = "github.com";
const REPOSITORY: &str = "Nitoeus/Realistic-Winter-Snow-Overhaul-Snow-Fix";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// Only `1.2.3`; tags of test releases do not count as updates.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| part.parse().ok());
        let version = Self(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The newest release, when it is newer than this program.
pub fn check() -> io::Result<Option<Version>> {
    let target = web::redirect(HOST, &format!("/{REPOSITORY}/releases/latest"))?;
    let newest = target.as_deref().and_then(tag_version);
    Ok(newest.filter(|version| Some(*version) > Version::parse(CURRENT)))
}

pub fn open_page(version: Version) -> io::Result<()> {
    let page = format!("https://{HOST}/{REPOSITORY}/releases/tag/v{version}");
    Command::new("explorer").arg(page).spawn().map(drop)
}

fn tag_version(location: &str) -> Option<Version> {
    let (_, tag) = location.split_once("/releases/tag/")?;
    Version::parse(tag.strip_prefix('v').unwrap_or(tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(Version::parse("1.10.0") > Version::parse("1.9.9"));
        assert!(Version::parse(CURRENT).is_some());
        for odd in ["", "1.2", "1.2.3.4", "1.2.3-beta", "../1.2.3"] {
            assert_eq!(Version::parse(odd), None, "{odd}");
        }
    }

    #[test]
    fn the_version_comes_from_the_redirect() {
        let page = "https://github.com/a/b/releases/tag/v1.2.0";
        assert_eq!(tag_version(page), Version::parse("1.2.0"));
        // Without a release GitHub redirects to the list.
        assert_eq!(tag_version("https://github.com/a/b/releases"), None);
    }

    #[test]
    #[ignore = "connects to GitHub"]
    fn github_answers() {
        let latest = |path| web::redirect(HOST, path).unwrap();
        let target = latest("/Nitoeus/TVMirror/releases/latest").unwrap();
        assert!(tag_version(&target).is_some(), "{target}");
        assert_eq!(latest("/Nitoeus/no-such-repository/releases/latest"), None);
    }
}
