//! OS and Herdr checks for the phone writer. This module grants no writer role.
use std::path::Path;

/// Result of checking the current process and the intended record location.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    Proved,
    NotProved(Reason),
}

/// Why the positive evidence is incomplete.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reason {
    Unsupported,
    NoPrivateOwnerAccount,
    UntrustedInstallation,
    UnprotectedCheckout,
    NotOwnerTerminal,
    OwnerCoreUnavailable,
}

impl std::fmt::Display for Reason {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Unsupported => "owner isolation is not supported on this host",
            Self::NoPrivateOwnerAccount => "the dedicated owner account is not established",
            Self::UntrustedInstallation => {
                "Docket or Herdr is not running from the trusted installation"
            }
            Self::UnprotectedCheckout => {
                "the checkout or Git common directory is outside the protected owner projects"
            }
            Self::NotOwnerTerminal => {
                "not running directly in the dedicated owner's Herdr terminal"
            }
            Self::OwnerCoreUnavailable => {
                "the dedicated owner's private Herdr endpoint could not be verified"
            }
        })
    }
}

/// Check the checkout and resolved Git common directory the owner action will use.
///
/// Recheck before saving, with the same paths handed to the existing writer.
/// This checks the enrolled local deployment, not who typed a particular key.
#[must_use]
pub fn check(checkout: &Path, common_dir: &Path) -> Verdict {
    #[cfg(target_os = "linux")]
    return match linux::verify(checkout, common_dir) {
        Ok(()) => Verdict::Proved,
        Err(reason) => Verdict::NotProved(reason),
    };
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (checkout, common_dir);
        Verdict::NotProved(Reason::Unsupported)
    }
}

#[cfg(target_os = "linux")]
mod linux;
