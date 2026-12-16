use serde::Serialize;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize)]
pub struct Error {
    pub code: String,
    pub field: String,
    pub message: String,
    pub hint: String,
    pub retryable: bool,
}

impl Error {
    pub fn new(
        code: &str,
        field: impl Into<String>,
        message: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self {
            code: code.to_owned(),
            field: field.into(),
            message: message.into(),
            hint: hint.into(),
            retryable: false,
        }
    }

    pub fn at(mut self, parent: &str) -> Self {
        self.field = format!("{parent}.{}", self.field);
        self
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at {}: {}. {}",
            self.code, self.field, self.message, self.hint
        )
    }
}
impl std::error::Error for Error {}
