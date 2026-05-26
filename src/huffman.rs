use super::bit_stream::{BitAccess, BitStream};
use super::error::{ErrorType, JpegParserError, Result};

pub enum HuffmanType {
    DC,
    AC,
}
struct HuffmanValue {
    code: u32,
    length: u8,
    symbol: u8,
}

pub struct HuffmanTable {
    pub id: u8,
    pub kind: HuffmanType,
    values: Vec<HuffmanValue>,
}

impl HuffmanTable {
    /// `data` must be the bytes after the marker (segment).
    ///
    /// Layout:
    /// - 2 bytes: length
    /// - 1 byte: info
    /// - 16 bytes: counts for lengths
    /// - Variable bytes: symbols
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 19 {
            return Err(JpegParserError {
                kind: ErrorType::HuffmanError,
                message: "Invalid Huffman table length".to_string(),
                source: None,
            });
        }

        let id = data[2].cut_bits(0..4);
        let kind = if data[2].get_bit(4) {
            HuffmanType::AC
        } else {
            HuffmanType::DC
        };
        let counts = &data[3..=18];
        let num_entries = counts.iter().map(|&x| x as usize).sum::<usize>();

        if data.len() < 19 + num_entries {
            return Err(JpegParserError {
                kind: ErrorType::HuffmanError,
                message: "Not enough symbol bytes for Huffman table".to_string(),
                source: None,
            });
        }

        let mut values = Vec::with_capacity(num_entries);
        let mut code: u32 = 0;

        // Copilot generated this algorithm.
        for (length, amount) in (1..=16).zip(counts.iter()) {
            for _ in 0..*amount {
                let symbol = data[19 + values.len()];
                values.push(HuffmanValue {
                    code,
                    length,
                    symbol,
                });
                code += 1;
            }
            code <<= 1;
        }

        Ok(Self { id, kind, values })
    }

    /// Copilot generated this function.
    pub fn get_next_symbol(&self, image_data: &mut BitStream) -> Result<u8> {
        let mut length = 1;
        let mut code: u32 = match image_data.next_bit() {
            Some(true) => 1,
            _ => 0,
        };

        let mut iter = self.values.iter();
        while let Some(entry) = iter.next() {
            for _ in length..entry.length {
                length += 1;
                code = (code << 1) | image_data.next_bit().unwrap_or(false) as u32;
            }
            if code == entry.code {
                return Ok(entry.symbol);
            }
        }

        Err(JpegParserError {
            kind: ErrorType::HuffmanError,
            message: "Invalid Huffman code in bitstream".to_string(),
            source: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_bytes_parses_id() {
        // Slice layout: [0..1]=length, [2]=info
        let mut data = vec![0u8; 19];
        let id: u8 = 0x03;
        data[2] = id;

        let table = HuffmanTable::from_bytes(&data).expect("Should parse table");
        assert_eq!(table.id, id);
    }

    #[test]
    fn from_bytes_parses_kind_ac() {
        let mut data = vec![0u8; 19];
        // Set bit 4 to 1 to indicate AC
        data[2] = 1 << 4;

        let table = HuffmanTable::from_bytes(&data).expect("Should parse table");

        assert!(
            matches!(table.kind, HuffmanType::AC),
            "Expected AC huffman type"
        );
    }

    #[test]
    fn from_bytes_parses_kind_dc() {
        let mut data = vec![0u8; 19];
        data[2] = 0;

        let table = HuffmanTable::from_bytes(&data).expect("Should parse table");
        assert!(
            matches!(table.kind, HuffmanType::DC),
            "Expected DC huffman type"
        );
    }

    #[test]
    fn from_bytes_values_length_matches_counts() {
        // Prepare buffer with length (2) + info (1) + counts (16) + symbols (3) = 22
        let mut data = vec![0u8; 22];
        // info byte: id = 2 (lower 4 bits)
        data[2] = 0x02;
        // counts at data[3..=18]
        data[3] = 2; // codes of length 1
        data[4] = 1; // codes of length 2

        // Provide three symbols starting at index 19
        data[19] = 10;
        data[20] = 20;
        data[21] = 30;

        let expected_count: usize = data[3..=18].iter().map(|&x| x as usize).sum();

        let table = HuffmanTable::from_bytes(&data).expect("Should parse table");
        assert_eq!(table.values.len(), expected_count);
    }
}
