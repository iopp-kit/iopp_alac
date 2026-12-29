//! ALAC payload failures. Concrete reasons map onto shared [`iopp_core`] kinds.

use iopp_core::{ErrorKind, Protocol, ProtocolError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlacError {
    BadLength,
    Adapter { detail: String },
}

impl AlacError {
    pub fn adapter(detail: impl Into<String>) -> Self {
        Self::Adapter {
            detail: detail.into(),
        }
    }
}

impl std::fmt::Display for AlacError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadLength => write!(f, "bad length"),
            Self::Adapter { detail } => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for AlacError {}

impl ProtocolError for AlacError {
    fn protocol(&self) -> Protocol {
        Protocol::ALAC
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::BadLength => ErrorKind::Validation,
            Self::Adapter { .. } => ErrorKind::Transient,
        }
    }
}
