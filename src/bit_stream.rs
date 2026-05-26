use std::ops::{Bound, RangeBounds};

// This might become handy in your implementation
pub trait BitAccess {
    fn get_bit(&self, index: usize) -> bool;
    fn cut_bits<T: RangeBounds<usize>>(&self, range: T) -> Self;
}

impl BitAccess for u8 {
    fn get_bit(&self, index: usize) -> bool {
        if index >= 8 {
            panic!("Provided index is too large! index >= 8");
        }
        *self >> index & 1 == 1
    }

    fn cut_bits<T: RangeBounds<usize>>(&self, range: T) -> u8 {
        let (start, end): (usize, usize) = get_bounds(range, 7);
        let l_shift: usize = 7 - end;
        (*self << l_shift) >> (start + l_shift)
    }
}

fn get_bounds<T: RangeBounds<usize>>(range: T, max: usize) -> (usize, usize) {
    let start: usize = match range.start_bound() {
        Bound::Included(&x) => x,
        Bound::Excluded(&x) => x + 1,
        Bound::Unbounded => 0,
    };
    if start > max {
        panic!("Provided start index is too large. index > {max}");
    }

    let end: usize = match range.end_bound() {
        Bound::Included(&x) => x,
        Bound::Excluded(&x) if x > 0 => x - 1,
        Bound::Excluded(_) => panic!("Provided end index is negative."),
        Bound::Unbounded => max,
    };
    if end > max {
        panic!("Provided end index is too large. index > {max}");
    }

    if start > end {
        panic!("The start index is larger than the end index. {start} > {end}");
    }
    (start, end)
}

pub struct BitStream<'a> {
    data: &'a [u8],
    byte_position: usize,
    bit_position: usize,
}
impl<'a> BitStream<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_position: 0,
            bit_position: 0,
        }
    }

    pub fn next_bit(&mut self) -> Option<bool> {
        let bit_value = self
            .data
            .get(self.byte_position)?
            .get_bit(7 - self.bit_position);

        self.bit_position += 1;
        if self.bit_position == 8 {
            self.byte_position += 1;
            self.bit_position = 0;
        }

        Some(bit_value)
    }

    pub fn next_bits(&mut self, amount: usize) -> Option<u32> {
        if amount > 32 {
            panic!("Given amount is to large! get_bits only supports up to 32 bits.");
        }

        let mut bits = 0;
        for _ in 0..amount {
            bits = (bits << 1) | self.next_bit()? as u32;
        }

        Some(bits)
    }
}
