//! Which of the runner's environment variables a step may inherit.
//!
//! A step never sees the runner's whole environment: once the runner holds
//! credentials (such as its controller token), any step could read them from
//! there. A step starts from an empty environment instead, gets back only the
//! variables in [`INHERITED_VARS`] that the runner itself has, and then its own
//! declared variables on top.

use std::ffi::{OsStr, OsString};

/// Variables a step inherits from the runner on Unix (Linux, macOS, BSDs):
/// enough to find programs, locate the user's home and temp directories, and
/// keep the locale and time zone, so text and dates come out as expected.
#[cfg(unix)]
pub const INHERITED_VARS: &[&str] = &[
    "PATH", "HOME", "USER", "LOGNAME", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "TMPDIR",
];

/// Variables a step inherits from the runner on Windows. Besides `PATH` and the
/// user and temp directories, many programs fail to start without
/// `SystemRoot`/`windir`, and `PATHEXT` and `COMSPEC` are needed to run
/// scripts and `cmd`.
#[cfg(windows)]
pub const INHERITED_VARS: &[&str] = &[
    "PATH",
    "PATHEXT",
    "SystemRoot",
    "SystemDrive",
    "windir",
    "COMSPEC",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
];

/// Whether a step inherits the runner's variable called `name`.
///
/// Names are matched exactly on Unix and ignoring ASCII case on Windows,
/// where `Path` and `PATH` are the same variable. A name that is not valid
/// UTF-8 never matches.
#[must_use]
pub fn is_inherited(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    INHERITED_VARS.iter().any(|allowed| {
        if cfg!(windows) {
            allowed.eq_ignore_ascii_case(name)
        } else {
            *allowed == name
        }
    })
}

/// The variables in `vars` that a step inherits (see [`is_inherited`]), in
/// their original order. Pass `std::env::vars_os()` for the runner's own.
pub fn inherited_env(
    vars: impl IntoIterator<Item = (OsString, OsString)>,
) -> impl Iterator<Item = (OsString, OsString)> {
    vars.into_iter().filter(|(name, _)| is_inherited(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        pairs
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value)))
            .collect()
    }

    #[test]
    fn keeps_allowlisted_variables_and_drops_the_rest() {
        let runner = vars(&[
            ("PATH", "/usr/bin"),
            ("BATCHCTRL_RUNNER_TOKEN", "secret"),
            ("AWS_SECRET_ACCESS_KEY", "secret"),
        ]);
        let kept: Vec<_> = inherited_env(runner).collect();
        assert_eq!(kept, vars(&[("PATH", "/usr/bin")]));
    }

    #[test]
    fn every_allowlisted_name_is_inherited() {
        for name in INHERITED_VARS {
            assert!(is_inherited(OsStr::new(name)), "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn names_are_case_sensitive_on_unix() {
        assert!(!is_inherited(OsStr::new("Path")));
    }

    #[cfg(windows)]
    #[test]
    fn names_ignore_case_on_windows() {
        assert!(is_inherited(OsStr::new("Path")));
        assert!(is_inherited(OsStr::new("SYSTEMROOT")));
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_names_are_dropped() {
        use std::os::unix::ffi::OsStrExt;
        assert!(!is_inherited(OsStr::from_bytes(b"PATH\xff")));
    }
}
