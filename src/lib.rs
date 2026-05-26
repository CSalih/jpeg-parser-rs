use crate::application_header::ApplicationHeader;
use crate::bit_stream::BitStream;
use crate::error::{ErrorType, JpegParserError};
use crate::image_data::ImageData;
use crate::zigzag::reverse_zigzag;
use error::Result;
use huffman::{HuffmanTable, HuffmanType};
use marker::Marker;
use quantization::QuantizationTable;

mod application_header;
pub mod bit_stream;
pub mod error;
pub mod huffman;
mod image_data;
pub mod marker;
pub mod quantization;
mod zigzag;

const MAX_COMPONENT_COUNT: usize = 4;

pub type DctBlock = [[i16; 8]; 8];

pub enum DctCoefficients {
    Grayscale {
        y: Vec<DctBlock>,
    },
    YCbCr {
        y: Vec<DctBlock>,
        cb: Vec<DctBlock>,
        cr: Vec<DctBlock>,
    },
}

struct FrameComponent {
    id: u8,
    qt_id: u8,
    horizontal_factor: u8,
    vertical_factor: u8,
}

struct ScanComponent {
    id: u8,
    dc_table: u8,
    ac_table: u8,
}

struct JpegSegments<'a> {
    markers: Vec<Marker>,
    app0: Option<&'a [u8]>,
    quantization: Vec<&'a [u8]>,
    huffman: Vec<&'a [u8]>,
    frame: Option<&'a [u8]>,
    scan: Option<&'a [u8]>,
    image_data: Option<&'a [u8]>,
}

pub struct JpegParser {
    markers: Vec<Marker>,
    quantization_tables: [Option<QuantizationTable>; MAX_COMPONENT_COUNT],
    huffman_tables: [Option<HuffmanTable>; 4],
    image_data: ImageData,
    height: u16,
    width: u16,
    frame_components: Vec<FrameComponent>,
    scan_components: Vec<ScanComponent>,
}

impl JpegParser {
    pub fn from_file(file_path: &str) -> Result<Self> {
        let data = std::fs::read(file_path)?;

        Self::from_bytes(&data)
    }

    /// Returns the markers as they appear in the file.
    pub fn get_ordered_markers(&self) -> &Vec<Marker> {
        &self.markers
    }

    pub fn get_image_size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    pub fn get_quantization_table(&self, id: usize) -> Option<&QuantizationTable> {
        if id < MAX_COMPONENT_COUNT {
            self.quantization_tables[id].as_ref()
        } else {
            None
        }
    }

    pub fn get_huffman_table(&self, kind: HuffmanType, id: usize) -> Option<&HuffmanTable> {
        let index = match kind {
            HuffmanType::DC => 0 + id,
            HuffmanType::AC => 2 + id,
        };

        self.huffman_tables.get(index).and_then(|opt| opt.as_ref())
    }

    pub fn get_image_data(&self) -> &Vec<u8> {
        &self.image_data.data
    }

    /// Copilot generated this function.
    pub fn get_dct_coefficients(&self) -> Result<DctCoefficients> {
        let mut bit_stream = BitStream::new(&self.image_data.data);

        if self.frame_components.is_empty() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "No frame components found".to_string(),
                source: None,
            });
        }

        let max_h = self
            .frame_components
            .iter()
            .map(|c| c.horizontal_factor)
            .max()
            .unwrap_or(1) as usize;
        let max_v = self
            .frame_components
            .iter()
            .map(|c| c.vertical_factor)
            .max()
            .unwrap_or(1) as usize;

        let mcu_width = (self.width as usize).div_ceil(8 * max_h);
        let mcu_height = (self.height as usize).div_ceil(8 * max_v);

        let mut blocks_per_component: Vec<Vec<DctBlock>> = self
            .frame_components
            .iter()
            .map(|c| {
                Vec::with_capacity(
                    mcu_width
                        * mcu_height
                        * (c.horizontal_factor as usize)
                        * (c.vertical_factor as usize),
                )
            })
            .collect();

        let mut prev_dc: Vec<i16> = vec![0; self.frame_components.len()];

        let receive_bits_signed = |bits: usize, bs: &mut BitStream| -> Result<i16> {
            if bits == 0 {
                return Ok(0);
            }
            let val = bs.next_bits(bits).ok_or(JpegParserError {
                kind: ErrorType::HuffmanError,
                message: "Unexpected end of bitstream while reading value".to_string(),
                source: None,
            })? as i32;

            let threshold = 1 << (bits - 1);
            Ok(if val >= threshold {
                val as i16
            } else {
                (val - ((1 << bits) - 1)) as i16
            })
        };

        for _my in 0..mcu_height {
            for _mx in 0..mcu_width {
                for sc in &self.scan_components {
                    let frame_idx = self
                        .frame_components
                        .iter()
                        .position(|c| c.id == sc.id)
                        .ok_or(JpegParserError {
                            kind: ErrorType::FileError,
                            message: format!("Scan references unknown component id {}", sc.id),
                            source: None,
                        })?;

                    let fc = &self.frame_components[frame_idx];

                    let qt =
                        self.get_quantization_table(fc.qt_id as usize)
                            .ok_or(JpegParserError {
                                kind: ErrorType::FileError,
                                message: format!("Quantization table {} not found", fc.qt_id),
                                source: None,
                            })?;

                    let qt_elements = qt.get_table_elements();
                    let mut qt_flat: [i16; 64] = [0; 64];
                    for i in 0..8 {
                        for j in 0..8 {
                            qt_flat[i * 8 + j] = qt_elements[i][j] as i16;
                        }
                    }
                    let qt_block = reverse_zigzag(qt_flat);

                    let dc_table = self
                        .get_huffman_table(HuffmanType::DC, sc.dc_table as usize)
                        .ok_or(JpegParserError {
                            kind: ErrorType::HuffmanError,
                            message: format!("Missing DC huffman table {}", sc.dc_table),
                            source: None,
                        })?;
                    let ac_table = self
                        .get_huffman_table(HuffmanType::AC, sc.ac_table as usize)
                        .ok_or(JpegParserError {
                            kind: ErrorType::HuffmanError,
                            message: format!("Missing AC huffman table {}", sc.ac_table),
                            source: None,
                        })?;

                    for _v in 0..fc.vertical_factor {
                        for _h in 0..fc.horizontal_factor {
                            let mut block_1d: [i16; 64] = [0; 64];

                            let dc_symbol = dc_table.get_next_symbol(&mut bit_stream)?;
                            let dc_diff = receive_bits_signed(dc_symbol as usize, &mut bit_stream)?;
                            let dc_value = prev_dc[frame_idx].wrapping_add(dc_diff);
                            prev_dc[frame_idx] = dc_value;
                            block_1d[0] = dc_value;

                            let mut idx = 1usize;
                            while idx < 64 {
                                let symbol = ac_table.get_next_symbol(&mut bit_stream)?;
                                if symbol == 0x00 {
                                    break;
                                }
                                if symbol == 0xF0 {
                                    idx += 16;
                                    continue;
                                }

                                let run = (symbol >> 4) as usize;
                                let size = (symbol & 0x0F) as usize;

                                idx += run;
                                if idx >= 64 {
                                    break;
                                }

                                let ac_val = receive_bits_signed(size, &mut bit_stream)?;
                                block_1d[idx] = ac_val;
                                idx += 1;
                            }

                            let mut block = reverse_zigzag(block_1d);
                            for i in 0..8 {
                                for j in 0..8 {
                                    block[i][j] = block[i][j].wrapping_mul(qt_block[i][j]);
                                }
                            }

                            blocks_per_component[frame_idx].push(block);
                        }
                    }
                }
            }
        }

        match self.frame_components.len() {
            1 => Ok(DctCoefficients::Grayscale {
                y: blocks_per_component.remove(0),
            }),
            3 => Ok(DctCoefficients::YCbCr {
                y: blocks_per_component.remove(0),
                cb: blocks_per_component.remove(0),
                cr: blocks_per_component.remove(0),
            }),
            n => Err(JpegParserError {
                kind: ErrorType::FileError,
                message: format!("Unsupported number of components: {}", n),
                source: None,
            }),
        }
    }

    fn from_bytes(data: &[u8]) -> Result<Self> {
        let segments = Self::scan_segments(data)?;

        let (width, height) = Self::parse_jpeg_size(segments.frame.ok_or(JpegParserError {
            kind: ErrorType::FileError,
            message: "Start of frame marker not found or truncated".to_string(),
            source: None,
        })?)?;
        let quantization_tables = Self::parse_quantization_table(&segments.quantization)?;
        let huffman_tables = Self::parse_huffman_table(&segments.huffman)?;
        let image_data = ImageData::from_bytes(segments.image_data.ok_or(JpegParserError {
            kind: ErrorType::FileError,
            message: "End marker not found".to_string(),
            source: None,
        })?)?;
        let frame_components =
            Self::parse_frame_components(segments.frame.ok_or(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of frame marker not found".to_string(),
                source: None,
            })?)?;
        let scan_components =
            Self::parse_scan_components(segments.scan.ok_or(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of scan marker not found".to_string(),
                source: None,
            })?)?;
        let _ = segments
            .app0
            .map(ApplicationHeader::from_bytes)
            .transpose()?;

        Ok(Self {
            markers: segments.markers,
            height,
            width,
            quantization_tables,
            huffman_tables,
            image_data,
            frame_components,
            scan_components,
        })
    }

    fn scan_segments(data: &[u8]) -> Result<JpegSegments<'_>> {
        if data.len() < 2 || Marker::from_bytes([data[0], data[1]]) != Some(Marker::StartOfImage) {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "File is not a JPEG image".to_string(),
                source: None,
            });
        }

        let mut segments = JpegSegments {
            markers: Vec::new(),
            app0: None,
            quantization: Vec::new(),
            huffman: Vec::new(),
            frame: None,
            scan: None,
            image_data: None,
        };

        let mut i = 0usize;
        let mut entropy_start: Option<usize> = None;

        while i + 1 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }

            let mut j = i + 1;
            while j < data.len() && data[j] == 0xFF {
                j += 1;
            }
            if j >= data.len() {
                break;
            }
            if data[j] == 0x00 {
                i = j + 1;
                continue;
            }

            let Some(marker) = Marker::from_bytes([0xFF, data[j]]) else {
                i = j + 1;
                continue;
            };

            segments.markers.push(marker);
            let marker_pos = i;

            match marker {
                Marker::StartOfImage => {
                    i = j + 1;
                }
                Marker::EndOfImage => {
                    if let Some(start) = entropy_start {
                        segments.image_data = Some(&data[start..marker_pos]);
                    }
                    break;
                }
                Marker::StartOfScan => {
                    let segment_start = j + 1;
                    let segment_end = Self::segment_end(data, segment_start)?;
                    segments.scan = Some(&data[segment_start..segment_end]);
                    entropy_start = Some(segment_end);
                    i = segment_end;
                }
                _ => {
                    let segment_start = j + 1;
                    let segment_end = Self::segment_end(data, segment_start)?;
                    let segment = &data[segment_start..segment_end];
                    match marker {
                        Marker::ApplicationDefaultHeader => segments.app0 = Some(segment),
                        Marker::QuantizationTable => segments.quantization.push(segment),
                        Marker::DefineHuffmanTable => segments.huffman.push(segment),
                        Marker::StartOfFrame => segments.frame = Some(segment),
                        _ => {}
                    }
                    i = segment_end;
                }
            }
        }

        if entropy_start.is_some() && segments.image_data.is_none() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "End marker not found".to_string(),
                source: None,
            });
        }

        Ok(segments)
    }

    fn segment_end(data: &[u8], segment_start: usize) -> Result<usize> {
        let length = Self::read_segment_length(data, segment_start)?;
        let segment_end = segment_start + length;
        if segment_end > data.len() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Invalid segment: segment extends beyond file".to_string(),
                source: None,
            });
        }
        Ok(segment_end)
    }

    fn read_segment_length(data: &[u8], segment_start: usize) -> Result<usize> {
        let bytes = data
            .get(segment_start..segment_start + 2)
            .ok_or(JpegParserError {
                kind: ErrorType::FileError,
                message: "Invalid segment: truncated length field".to_string(),
                source: None,
            })?;
        Ok(u16::from_be_bytes([bytes[0], bytes[1]]) as usize)
    }

    /// Reads the width and height of the image from the Start of Frame (SOF) marker in the JPEG file.
    ///
    /// Returns (width, height) if the size could be parsed, and None otherwise.
    fn parse_jpeg_size(segment: &[u8]) -> Result<(u16, u16)> {
        let length = Self::read_segment_length(segment, 0)?;
        if length < 7 || length > segment.len() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of frame marker not found or truncated".to_string(),
                source: None,
            });
        }

        let height = u16::from_be_bytes([segment[3], segment[4]]);
        let width = u16::from_be_bytes([segment[5], segment[6]]);
        Ok((width, height))
    }

    /// Reads the quantization table of the image from the Quantization marker in the JPEG file.
    ///
    /// Returns the quantization table of each component
    fn parse_quantization_table(
        segments: &[&[u8]],
    ) -> Result<[Option<QuantizationTable>; MAX_COMPONENT_COUNT]> {
        assert!(
            segments.len() <= MAX_COMPONENT_COUNT,
            "Too many quantization tables"
        );

        let mut quantization_tables = [None, None, None, None];
        for segment in segments {
            let quantization_table = QuantizationTable::from_bytes(segment)?;
            if let Some(qt) = quantization_tables.get_mut(quantization_table.id as usize) {
                *qt = Some(quantization_table);
            }
        }

        Ok(quantization_tables)
    }

    fn parse_huffman_table(segments: &[&[u8]]) -> Result<[Option<HuffmanTable>; 4]> {
        let mut tables: [Option<HuffmanTable>; 4] = [None, None, None, None];

        for segment in segments {
            let huffman_table = HuffmanTable::from_bytes(segment)?;

            let index = match huffman_table.kind {
                HuffmanType::DC => 0 + huffman_table.id as usize,
                HuffmanType::AC => 2 + huffman_table.id as usize,
            };
            tables[index] = Some(huffman_table);
        }

        Ok(tables)
    }

    fn parse_frame_components(segment: &[u8]) -> Result<Vec<FrameComponent>> {
        let length = Self::read_segment_length(segment, 0)?;
        if length < 8 || length > segment.len() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of frame segment truncated".to_string(),
                source: None,
            });
        }

        let num_components = segment[7] as usize;
        let expected_length = 8 + 3 * num_components;
        if expected_length > length {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of frame component entry truncated".to_string(),
                source: None,
            });
        }

        let mut comps = Vec::with_capacity(num_components);
        let mut offset = 8;
        for _ in 0..num_components {
            let id = segment[offset];
            let sampling = segment[offset + 1];
            let qt_id = segment[offset + 2];
            let horizontal_factor = (sampling >> 4) & 0b1111;
            let vertical_factor = sampling & 0b1111;
            comps.push(FrameComponent {
                id,
                qt_id,
                horizontal_factor,
                vertical_factor,
            });
            offset += 3;
        }

        Ok(comps)
    }

    fn parse_scan_components(segment: &[u8]) -> Result<Vec<ScanComponent>> {
        let length = Self::read_segment_length(segment, 0)?;
        if length < 3 || length > segment.len() {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Invalid StartOfScan segment length".to_string(),
                source: None,
            });
        }

        let num_components = segment[2] as usize;
        let expected_length = 3 + 2 * num_components;
        if expected_length > length {
            return Err(JpegParserError {
                kind: ErrorType::FileError,
                message: "Start of scan component entry truncated".to_string(),
                source: None,
            });
        }

        let mut comps = Vec::with_capacity(num_components);
        let mut offset = 3;
        for _ in 0..num_components {
            let id = segment[offset];
            let table_selector = segment[offset + 1];
            let dc_table = (table_selector >> 4) & 0b1111;
            let ac_table = table_selector & 0b1111;
            comps.push(ScanComponent {
                id,
                dc_table,
                ac_table,
            });
            offset += 2;
        }

        Ok(comps)
    }
}
