use jpeg_parser::JpegParser;
use std::time::Instant;

const ERROR: &str = "File should not cause any errors during parsing.";

#[test]
fn test_performance() {
    let path = "test_files/jpeg/large.jpg";

    let start = Instant::now();
    let parser = secprog_parser::JpegParser::from_file(path).expect(ERROR);
    let _coeffs = parser.get_dct_coefficients().expect(ERROR);
    let duration_dep = start.elapsed();

    let start = Instant::now();
    let parser = JpegParser::from_file(path).expect(ERROR);
    let _coeffs = parser.get_dct_coefficients().expect(ERROR);
    let my_duration = start.elapsed();

    let limit = duration_dep * 2;
    assert!(
        my_duration <= limit,
        "The parser must process the DCT coefficients significantly faster to pass this test."
    );
}
