use jpeg_parser::{DctCoefficients, JpegParser};

fn main() {
    let parser =
        JpegParser::from_file("test_files/jpeg/normal.jpg").expect("Failed to parse JPEG file.");
    let coefficients = parser
        .get_dct_coefficients()
        .expect("Failed to get DCT coefficients.");

    if let DctCoefficients::YCbCr { y, .. } = coefficients {
        println!("First Y block: {:?}", y[0]);
    }
}
