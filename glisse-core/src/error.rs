//! Public error and result types for the GLISSE framework.

use core::fmt;

/// Top-level error category for all GLISSE operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlisseError {
    /// Invalid configuration (e.g. negative size, out-of-range parameter).
    InvalidConfig { field: &'static str, reason: &'static str },
    /// A requested optical profile is not available (experimental or unimplemented).
    ProfileUnavailable { profile: String },
    /// Backdrop acquisition failed (capture denied, device lost, etc.).
    BackdropUnavailable { reason: String },
    /// GPU resource creation or device loss.
    GpuError { reason: String },
    /// The operation is not supported on the current platform.
    Unsupported { feature: &'static str },
}

impl fmt::Display for GlisseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlisseError::InvalidConfig { field, reason } => {
                write!(f, "invalid config for '{field}': {reason}")
            }
            GlisseError::ProfileUnavailable { profile } => {
                write!(f, "optical profile '{profile}' is not available")
            }
            GlisseError::BackdropUnavailable { reason } => {
                write!(f, "backdrop unavailable: {reason}")
            }
            GlisseError::GpuError { reason } => write!(f, "gpu error: {reason}"),
            GlisseError::Unsupported { feature } => {
                write!(f, "unsupported feature: {feature}")
            }
        }
    }
}

impl std::error::Error for GlisseError {}

/// Convenient result type used across the public API.
pub type GlisseResult<T> = Result<T, GlisseError>;

impl GlisseError {
    /// Construct an `InvalidConfig` error.
    pub fn invalid_config(field: &'static str, reason: &'static str) -> Self {
        Self::InvalidConfig { field, reason }
    }

    /// Construct a `ProfileUnavailable` error.
    pub fn profile_unavailable(profile: impl Into<String>) -> Self {
        Self::ProfileUnavailable { profile: profile.into() }
    }

    /// Construct a `BackdropUnavailable` error.
    pub fn backdrop_unavailable(reason: impl Into<String>) -> Self {
        Self::BackdropUnavailable { reason: reason.into() }
    }

    /// Construct a `GpuError`.
    pub fn gpu_error(reason: impl Into<String>) -> Self {
        Self::GpuError { reason: reason.into() }
    }

    /// Construct an `Unsupported` error.
    pub fn unsupported(feature: &'static str) -> Self {
        Self::Unsupported { feature }
    }
}
