use std::fmt;

#[derive(Debug, Clone, serde::Serialize)]
pub enum MbErrorKind {
    InvalidArgument,
    Io,
    #[allow(dead_code)]
    NotFound,
    BinaryFile,
    InvalidUtf8,
    #[allow(dead_code)]
    Regex,
    #[allow(dead_code)]
    CommandFailed,
    #[allow(dead_code)]
    ParseError,
    #[allow(dead_code)]
    ConfigError,
}

impl fmt::Display for MbErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MbErrorKind::InvalidArgument => write!(f, "invalid_argument"),
            MbErrorKind::Io => write!(f, "io"),
            MbErrorKind::NotFound => write!(f, "not_found"),
            MbErrorKind::BinaryFile => write!(f, "binary_file"),
            MbErrorKind::InvalidUtf8 => write!(f, "invalid_utf8"),
            MbErrorKind::Regex => write!(f, "regex"),
            MbErrorKind::CommandFailed => write!(f, "command_failed"),
            MbErrorKind::ParseError => write!(f, "parse_error"),
            MbErrorKind::ConfigError => write!(f, "config_error"),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MbError {
    pub kind: String,
    pub message: String,
}

impl MbError {
    pub fn new(kind: MbErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind: kind.to_string(),
            message: message.into(),
        }
    }
}

impl std::error::Error for MbError {}

impl std::fmt::Display for MbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.kind, self.message)
    }
}

impl From<std::io::Error> for MbError {
    fn from(e: std::io::Error) -> Self {
        Self::new(MbErrorKind::Io, e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_kind_display() {
        assert_eq!(MbErrorKind::InvalidArgument.to_string(), "invalid_argument");
        assert_eq!(MbErrorKind::Io.to_string(), "io");
    }

    #[test]
    fn error_new() {
        let e = MbError::new(MbErrorKind::NotFound, "file missing");
        assert_eq!(e.kind, "not_found");
        assert_eq!(e.message, "file missing");
    }

    #[test]
    fn error_display_format() {
        let e = MbError::new(MbErrorKind::Regex, "bad pattern");
        assert_eq!(e.to_string(), "[regex] bad pattern");
    }

    #[test]
    fn error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "oops");
        let e: MbError = io_err.into();
        assert_eq!(e.kind, "io");
    }
}
