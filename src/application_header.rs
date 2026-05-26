use crate::error::Result;
use crate::error::{ErrorType, JpegParserError};

pub struct ApplicationHeader {
    // Not used by the parser but may be used in the future.
}

impl ApplicationHeader {
    /// `data` must be the bytes after the marker (segment).
    ///
    /// Layout:
    /// - 2 bytes: length
    /// - 5 byte: identifier
    /// - 2 bytes: version
    /// - 1 byte: units
    /// - 1 byte: x_thumbnail
    /// - 1 byte: y_thumbnail
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        // Length includes the two length bytes themselves, minimal valid is 16 bytes
        let length = u16::from_be_bytes([data[0], data[1]]) as usize;
        if length > data.len() || length < 16 {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Invalid application header segment length".to_string(),
                source: None,
            });
        }

        // Verify identifier == "JFIF\0"
        let id_slice = &data[2..7];
        if id_slice != b"JFIF\0" {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "ApplicationDefaultHeader identifier is not JFIF".to_string(),
                source: None,
            });
        }

        // Version: 2 bytes ignored as not used by the parser
        let _version = u16::from_be_bytes([data[8], data[9]]);

        // Units: 00 = No units, 01 = Pixels per inch, 02 = Pixels per cm.
        let units = data[9];
        if units > 2 {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "ApplicationDefaultHeader contains invalid units".to_string(),
                source: None,
            });
        }

        let x_thumbnail = data[14] as usize;
        let y_thumbnail = data[15] as usize;

        // Expected total length: payload (14 + 3*x_thumb*y_thumb)
        if 2 + 14 + (3 * x_thumbnail * y_thumbnail) != length {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "ApplicationDefaultHeader contains corrupted segment length".to_string(),
                source: None,
            });
        }

        Ok(Self {})
    }
}
