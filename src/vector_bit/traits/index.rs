use crate::vector_bit::VectorBit;
use std::ops::Index;

impl Index<usize> for VectorBit {

    type Output = u8;

    #[inline(always)]
    fn index(&self, bit_index: usize) -> &Self::Output {
        const ZERO: u8 = 0;
        const ONE:  u8 = 1;
        return if unsafe { self.access_unsafe(bit_index) } != 0 { &ONE } else { &ZERO }
    }

}
