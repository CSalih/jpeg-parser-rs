use std::fs::{self, File};
use std::io::Read;

use jpeg_parser::bit_stream::BitStream;
use jpeg_parser::huffman::HuffmanType;
use jpeg_parser::marker::Marker;
use jpeg_parser::{DctBlock, DctCoefficients, JpegParser};

// If there are failing unit tests, the integration test will not be executed by running `cargo test`.
// You can add the `--no-fail-fast` flag to the command to force all tests to run.

macro_rules! marker_tests {
    ($($test_name:ident: ($file:expr, $expectation:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file)
                .expect("File should not cause any errors during parsing.");

            let result = parser.get_ordered_markers();
            assert_eq!(result, &$expectation, "Returned markers do not match the file structure.");
        }
    )*}
}

marker_tests! {
    test_markers_mono: (
        "test_files/jpeg/mono.jpg",
        [
            Marker::StartOfImage, Marker::ApplicationDefaultHeader, Marker::QuantizationTable,
            Marker::StartOfFrame, Marker::DefineHuffmanTable, Marker::DefineHuffmanTable,
            Marker::StartOfScan, Marker::EndOfImage
        ]
    ),
    test_markers_normal: (
        "test_files/jpeg/normal.jpg",
        [
            Marker::StartOfImage, Marker::ApplicationDefaultHeader, Marker::QuantizationTable,
            Marker::QuantizationTable, Marker::StartOfFrame, Marker::DefineHuffmanTable,
            Marker::DefineHuffmanTable, Marker::DefineHuffmanTable, Marker::DefineHuffmanTable,
            Marker::StartOfScan, Marker::EndOfImage
        ]
    )
}

macro_rules! image_size_tests {
    ($($test_name:ident: ($file:expr, $expectation:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file)
                .expect("File should not cause any errors during parsing.");

            let result = parser.get_image_size();
            assert_eq!(result, $expectation, "Returned image size differs from the one specified in the file.");
        }
    )*}
}

image_size_tests! {
    test_image_size_block: ("test_files/jpeg/block_mono.jpg", (8, 8)),
    test_image_size_normal: ("test_files/jpeg/normal.jpg", (1024, 1024)),
    test_image_size_horizontal: ("test_files/jpeg/ratio.jpg", (1365, 1024))
}

macro_rules! quantization_table_tests {
    ($($test_name:ident: ($file:expr, $table_id:expr, $expectation:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file)
                .expect("File should not cause any errors during parsing.");

            let result = parser.get_quantization_table($table_id).map(|t| t.get_table_elements());
            assert_eq!(result, $expectation.as_ref(), "Returned quantization table differs from the one specified in the file.");
        }
    )*}
}

quantization_table_tests! {
    test_quantization_table_normal_0: (
        "test_files/jpeg/normal.jpg", 0,
        Some([
            [ 6,  4,  5,  6,  5,  4,  6,  6],
            [ 5,  6,  7,  7,  6,  8, 10, 16],
            [10, 10,  9,  9, 10, 20, 14, 15],
            [12, 16, 23, 20, 24, 24, 23, 20],
            [22, 22, 26, 29, 37, 31, 26, 27],
            [35, 28, 22, 22, 32, 44, 32, 35],
            [38, 39, 41, 42, 41, 25, 31, 45],
            [48, 45, 40, 48, 37, 40, 41, 40],
        ])
    ),
    test_quantization_table_normal_1: (
        "test_files/jpeg/normal.jpg", 1,
        Some([
            [ 6,  7,  7, 10,  8, 10, 19, 10],
            [10, 19, 40, 26, 22, 26, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
            [40, 40, 40, 40, 40, 40, 40, 40],
        ])
    ),
    test_quantization_table_mono_1: (
        "test_files/jpeg/mono.jpg", 1,
        None
    )
}

macro_rules! huffman_table_tests {
    ($($test_name:ident: ($file:expr, $table:expr, $setup_file:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file)
                .expect("File should not cause any errors during parsing.");

            let huffman_table = parser.get_huffman_table($table.0, $table.1);

            match (huffman_table, $setup_file) {
                (Some(table), Some(setup)) => {
                    let setup = fs::read(setup).expect("Failed to setup the test. Setup file not readable.");
                    let size = u16::from_be_bytes([setup[0], setup[1]]) as usize;
                    let expected_symbols = &setup[2..(size + 2)];
                    let mut bit_stream = BitStream::new(&setup[(size + 2)..]);

                    for symbol in expected_symbols.iter() {
                        let result = table.get_next_symbol(&mut bit_stream)
                            .expect("Failed to get the next symbol from the Huffman table.");

                        assert_eq!(result, *symbol, "Decoded symbol does not match the expected value.");
                    }
                },
                (None, Some(_)) => panic!("There should be a Huffman table with this id."),
                (Some(_), None) => panic!("There should not be a Huffman table with this id."),
                _ => (),
            }
        }
    )*}
}

huffman_table_tests! {
    test_huffman_table_normal_dc_0: (
        "test_files/jpeg/normal.jpg",
        (HuffmanType::DC, 0),
        Some("test_files/huffman/huffman_dc_0.bin")
    ),
    test_huffman_table_normal_dc_1: (
        "test_files/jpeg/normal.jpg",
        (HuffmanType::DC, 1),
        Some("test_files/huffman/huffman_dc_1.bin")
    ),
    test_huffman_table_normal_ac_0: (
        "test_files/jpeg/normal.jpg",
        (HuffmanType::AC, 0),
        Some("test_files/huffman/huffman_ac_0.bin")
    ),
    test_huffman_table_normal_ac_1: (
        "test_files/jpeg/normal.jpg",
        (HuffmanType::AC, 1),
        Some("test_files/huffman/huffman_ac_1.bin")
    ),
    test_huffman_mono_dc_1: (
        "test_files/jpeg/mono.jpg",
        (HuffmanType::DC, 1),
        None::<&str>
    ),
    test_huffman_mono_ac_1: (
        "test_files/jpeg/mono.jpg",
        (HuffmanType::AC, 1),
        None::<&str>
    )
}

macro_rules! ff00_replacement_tests {
    ($($test_name:ident: ($file:expr, $setup_file:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file).expect("File should not cause any errors during parsing.");
            let expectation = fs::read($setup_file).expect("Failed to setup the test. Setup file not readable.");
            let result = parser.get_image_data();

            assert_eq!(result.len(), expectation.len(), "The image data length differs from the expected length.");
            for (i, (byte, expected_byte)) in result.iter().zip(expectation.iter()).enumerate() {
                assert_eq!(byte, expected_byte, "The image data differs from the expected data at byte {i}.");
            }
        }
    )*}
}

ff00_replacement_tests! {
    test_ff00_replacement_normal: (
        "test_files/jpeg/normal.jpg",
        "test_files/data/normal_image_data.bin"
    ),
    test_ff00_replacement_small: (
        "test_files/jpeg/small.jpg",
        "test_files/data/small_image_data.bin"
    ),
    test_ff00_replacement_flip: (
        "test_files/jpeg/flip.jpg",
        "test_files/data/flip_image_data.bin"
    )
}

macro_rules! dct_coefficients_tests {
    ($($test_name:ident: ($file:expr, $setup_file:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file)
                .expect("File should not cause any errors during parsing.");

            let result = parser.get_dct_coefficients()
                .expect("get_dct_coefficients() should not return an error in this case.");

            let mut buffer = [0; 3];
            let mut file = File::open($setup_file).expect("Unable to open setup file.");
            file.read(&mut buffer).expect("Unable to read setup file.");
            let size = u16::from_be_bytes([buffer[0], buffer[1]]);
            let num_components = buffer[2];

            match result {
                DctCoefficients::Grayscale { y } => {
                    assert_eq!(num_components, 1, "Number of components should be {num_components}.");
                    assert_eq!(y.len(), size as usize, "Incorrect size of Y DCT coefficients vector.");
                    check(&mut file, "Y", &y);
                },
                DctCoefficients::YCbCr { y, cb, cr } => {
                    assert_eq!(num_components, 3, "Number of components should be {num_components}.");
                    assert_eq!(y.len(), size as usize, "Incorrect size of Y DCT coefficients vector.");
                    check(&mut file, "Y", &y);
                    assert_eq!(cb.len(), size as usize, "Incorrect size of Cb DCT coefficients vector.");
                    check(&mut file, "Cb", &cb);
                    assert_eq!(cr.len(), size as usize, "Incorrect size of Cr DCT coefficients vector.");
                    check(&mut file, "Cr", &cr);
                }
            }
        }
    )*}
}

fn check(file: &mut File, name: &str, blocks: &Vec<DctBlock>) {
    let mut buffer = [0; 128];
    for b in 0..blocks.len() {
        let block = blocks[b];
        file.read(&mut buffer).expect("Unable to read setup file.");
        let block_buffer = structure_block(buffer);
        assert_eq!(
            block_buffer, block,
            "Wrong {} DCT coefficient in block {b}.",
            name
        );
    }
}

fn structure_block(buffer: [u8; 128]) -> [[i16; 8]; 8] {
    let mut block = [[0; 8]; 8];
    for i in 0..8 {
        for j in 0..8 {
            block[i][j] =
                i16::from_be_bytes([buffer[2 * (i * 8 + j)], buffer[2 * (i * 8 + j) + 1]]);
        }
    }
    block
}

dct_coefficients_tests! {
    test_dct_coefficients_block_mono: (
        "test_files/jpeg/block_mono.jpg",
        "test_files/coefficients/block_mono_coefficients.bin"
    ),
    test_dct_coefficients_block_color: (
        "test_files/jpeg/block_color.jpg",
        "test_files/coefficients/block_color_coefficients.bin"
    ),
    test_dct_coefficients_normal: (
        "test_files/jpeg/normal.jpg",
        "test_files/coefficients/normal_coefficients.bin"
    ),
    test_dct_coefficients_flip: (
        "test_files/jpeg/flip.jpg",
        "test_files/coefficients/flip_coefficients.bin"
    ),
    test_dct_coefficients_ratio: (
        "test_files/jpeg/ratio.jpg",
        "test_files/coefficients/ratio_coefficients.bin"
    )
}

macro_rules! error_tests {
    ($($test_name:ident: ($file:expr, $reason:expr)),*) => {$(
        #[test]
        fn $test_name() {
            let parser = JpegParser::from_file($file);
            assert!(
                parser.is_err() ||  parser.unwrap().get_dct_coefficients().is_err(),
                "File should cause an error during parsing. Reason: {}", $reason
            );
        }
    )*}
}

error_tests! {
    test_error_1: (
        "test_files/jpeg/invalid1.jpg",
        "This is definitely not a JPEG file."
    ),
    test_error_2: (
        "test_files/jpeg/invalid2.jpg",
        "ApplicationDefaultHeader contains corrupted segment length."
    ),
    test_error_3: (
        "test_files/jpeg/invalid3.jpg",
        "Number of entries does not match number of listed symbols in the first Huffman table."
    ),
    test_error_4: (
        "test_files/jpeg/invalid4.jpg",
        "One Huffman table needed for decoding is missing."
    ),
    test_error_5: (
        "test_files/jpeg/invalid5.jpg",
        "File ends in the middle of the StartOfScan segment."
    )
}
