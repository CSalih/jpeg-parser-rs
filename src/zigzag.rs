/// Zig-Zag order based on the ISO/IEC 10918-1: 1993(E) standard, section 4.4.
///
/// The numbers in this array represent the 1D indices of an 8x8 grid (where 0 is the
/// top-left and 63 is the bottom-right). Traversing the grid in this specific order
/// moves diagonally back and forth across the block.
#[rustfmt::skip]
const ZIG_ZAG_ORDER: [usize; 64] = [
    0,   1,  8, 16,  9,  2,  3, 10,
    17, 24, 32, 25, 18, 11,  4,  5,
    12, 19, 26, 33, 40, 48, 41, 34,
    27, 20, 13,  6,  7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36,
    29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46,
    53, 60, 61, 54, 47, 55, 62, 63,
];

pub fn reverse_zigzag(input: [i16; 64]) -> [[i16; 8]; 8] {
    let mut output = [[0; 8]; 8];
    for (&zig_zag_position, &input_value) in ZIG_ZAG_ORDER.iter().zip(input.iter()) {
        output[zig_zag_position / 8][zig_zag_position % 8] = input_value;
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{ZIG_ZAG_ORDER, reverse_zigzag};
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    macro_rules! zig_tag_order_tests {
        ($($test_name:ident: ($index:expr, $expected:expr)),* $(,)?) => {$(
            #[test]
            fn $test_name() {
                assert_eq!(ZIG_ZAG_ORDER[$index], $expected);
            }
        )*}
    }

    macro_rules! reverse_zig_zag_tests {
        ($($test_name:ident: ($index:expr)),*) => {$(
            #[test]
            fn $test_name() {
                let expected = 1;
                let mut output = [0; 64];
                output[$index] = expected;
                let actual = reverse_zigzag(output);

                let position = ZIG_ZAG_ORDER[$index];
                assert_eq!(actual[position / 8][position % 8], expected);
            }
        )*}
    }

    reverse_zig_zag_tests! {
        test_reverse_zig_zag_of_index_0: (0),
        test_reverse_zig_zag_of_index_1: (1),
        test_reverse_zig_zag_of_index_2: (5),
        test_reverse_zig_zag_of_index_3: (6),
        test_reverse_zig_zag_of_index_4: (14),
        test_reverse_zig_zag_of_index_5: (15),
        test_reverse_zig_zag_of_index_8: (3),
        test_reverse_zig_zag_of_index_16: (4),
        test_reverse_zig_zag_of_index_63: (63)
    }

    zig_tag_order_tests! {
        zig_tag_pos_0: (0, 0),
        zig_tag_pos_1: (1, 1),
        zig_tag_pos_2: (2, 8),
        zig_tag_pos_3: (3, 16),
        zig_tag_pos_4: (4, 9),
        zig_tag_pos_5: (5, 2),
        zig_tag_pos_8: (8, 17),
        zig_tag_pos_16: (16, 12),
        zig_tag_pos_63: (63, 63),
    }

    #[test]
    fn test_reverse_zigzag() {
        let mut input: [i16; 64] = [0; 64];
        for i in 0..64 {
            input[i] = i as i16;
        }

        let mut hasher = DefaultHasher::new();
        reverse_zigzag(input).hash(&mut hasher);
        let checksum = hasher.finish();

        assert_eq!(checksum, 15753534925534853054);
    }
}
