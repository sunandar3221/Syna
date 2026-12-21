use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct SynaError {
    pub message: String,
    pub line: Option<usize>,
    pub col: Option<usize>,
}

impl SynaError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: None,
            col: None,
        }
    }

    pub fn at(message: impl Into<String>, line: usize, col: usize) -> Self {
        Self {
            message: message.into(),
            line: Some(line),
            col: Some(col),
        }
    }
}

impl fmt::Display for SynaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.line, self.col) {
            (Some(line), Some(col)) => write!(f, "[{}:{}] {}", line, col, self.message),
            (Some(line), None) => write!(f, "[line {}] {}", line, self.message),
            _ => f.write_str(&self.message),
        }
    }
}

impl Error for SynaError {}
