// SPDX-License-Identifier: AGPL-3.0-or-later

use std::{fmt, panic::Location};

/// Two sites always compare equal, so an error that holds one keeps its equality.
#[derive(Clone, Copy)]
pub struct FailureSite(&'static Location<'static>);

impl FailureSite {
    #[track_caller]
    pub fn here() -> Self {
        Self(Location::caller())
    }
}

impl PartialEq for FailureSite {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for FailureSite {}

impl fmt::Debug for FailureSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = self.0.file();
        let file = file.rsplit_once("/src/").map_or(file, |(_, tail)| tail);
        write!(f, "at {file}:{}", self.0.line())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reason {
    reason: &'static str,
    site: FailureSite,
}

impl Reason {
    #[track_caller]
    pub fn new(reason: &'static str) -> Self {
        Self {
            reason,
            site: FailureSite::here(),
        }
    }
}

impl fmt::Debug for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\"{}\" {:?}", self.reason, self.site)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reason_names_the_check_and_crate_relative_line() {
        let text = format!("{:?}", Reason::new("example check"));
        assert!(
            text.starts_with("\"example check\" at failure_site.rs:"),
            "{text}"
        );
    }

    #[test]
    fn site_is_one_pointer_and_sites_compare_equal() {
        assert_eq!(size_of::<FailureSite>(), size_of::<usize>());
        let first = FailureSite::here();
        assert!(format!("{first:?}").starts_with("at failure_site.rs:"));
        assert_eq!(first, FailureSite::here());
    }
}
