use crate::MAX_COMPONENT_COUNT;
use std::io::Result;

/// The JPEG header defines the destination for quantization tables using a
/// 4-bit identifier in the DQT (Define Quantization Table) marker.
/// However, the specification specifically restricts the valid values
/// for these identifiers to 0, 1, 2, and 3.
///
/// Component, Channel, Table Mapping<br>
/// 0, Y (Luma), Table 0<br>
/// 1, Cb (Chroma Blue), Table 1<br>
/// 2, Cr (Chroma Red), Table 1<br>
/// 3, K (Black/Alpha), Table 2 or 3<br>
///
/// JPEG quantization tables are stored in the file as 64 values in zig-zag order.
/// We keep them in natural 8x8 row-major order for easier use during dequantization.
#[derive(Debug)]
pub struct QuantizationTable {
    pub id: u8,
    pub size: u8,
    elements: [[u8; 8]; 8],
}

impl QuantizationTable {
    /// `data` must be the bytes after the marker (segment).
    ///
    /// Layout:
    /// - 2 bytes: length
    /// - 1 byte: information (4 bit: size; 4 bit: id)
    /// - 64 or 128 bytes: table data (8-bit or 16-bit values)
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        // The size is stored in the following format:
        // - 2 bytes: length of the QT segment (including these 2 bytes).
        // - 1 byte: information about 64 or 128 bytes of table data
        // - 64 or 128 bytes: table data
        let length = u16::from_be_bytes([data[0], data[1]]);
        assert_eq!(
            length, 67,
            "Multi byte quantization table length not supported yet"
        );

        // High 4 bits are the table id, low 4 bits are the table size.
        let information = data[2];
        let table_size = (information >> 4) & 0b11;
        assert!(
            table_size == 0 || table_size == 1,
            "Invalid quantization table size: {}",
            table_size
        );
        assert_eq!(
            table_size, 0,
            "16-bit quantization tables are not supported yet"
        );

        let table_id = information & 0b1111;
        assert!(
            table_id < MAX_COMPONENT_COUNT as u8,
            "Invalid quantization table id: {}",
            table_id
        );

        let qt_data_offset = 3;
        let table_data = &data[qt_data_offset..qt_data_offset + 64];
        let table_data: [u8; 64] = table_data
            .try_into()
            .expect("Invalid quantization table data length");

        // Convert table data to 8x8 elements
        let mut elements = [[0u8; 8]; 8];
        for (i, &value) in table_data.iter().enumerate() {
            elements[i / 8][i % 8] = value;
        }

        Ok(Self {
            id: table_id,
            size: table_size,
            elements,
        })
    }

    /// Borrow the 8x8 elements of this table.
    pub fn get_table_elements(&self) -> &[[u8; 8]; 8] {
        &self.elements
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_quantization_id() {
        let mut data = [0u8; 67];
        data[1] = 0x43;
        data[2] = 0x00; // Information byte: table id 0, table size 0 (8-bit values)

        let actual =
            QuantizationTable::from_bytes(&data).expect("Failed to parse quantization table");

        assert_eq!(actual.id, 0);
    }
}
