use crate::error::Result;

pub struct ImageData {
    pub data: Vec<u8>,
}

impl ImageData {
    /// `data` must be the bytes after the marker (segment).
    ///
    /// Layout:
    /// - Variable bytes: image data
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        let processed_data = replace_ff00(data);

        Ok(Self {
            data: processed_data,
        })
    }
}

/// Fix byte stuffing a 0xFF followed by 0x00 must be interpreted as 0xFF.
fn replace_ff00(data: &[u8]) -> Vec<u8> {
    let mut image_data: Vec<u8> = Vec::with_capacity(data.len());
    let mut iter = data.iter().peekable();

    while let Some(value) = iter.next() {
        image_data.push(*value);

        if *value == 0xff
            && let Some(&&next_value) = iter.peek()
            && next_value == 0x00
        {
            iter.next(); // consume 0x00
        }
    }
    image_data
}
