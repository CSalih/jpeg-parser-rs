use std::io;
use std::{
    error::Error,
    fmt::{Display, Formatter},
};

pub type Result<T> = std::result::Result<T, JpegParserError>;

#[derive(Debug)]
pub enum ErrorType {
    FileError,
    // Your error types
    HuffmanError,
}

#[derive(Debug)]
pub struct JpegParserError {
    pub kind: ErrorType,
    pub message: String,
    pub source: Option<Box<dyn Error>>,
}

impl Display for JpegParserError {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(
            f,
            "JpegParserError of type {:?} and message \"{}\"",
            self.kind, self.message
        )
    }
}

impl Error for JpegParserError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_ref().map(|e| e.as_ref())
    }
}

impl From<io::Error> for JpegParserError {
    fn from(error: io::Error) -> Self {
        JpegParserError {
            kind: ErrorType::FileError,
            message: error.to_string(),
            source: Some(Box::new(error)),
        }
    }
}
