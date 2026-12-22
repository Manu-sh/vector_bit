use crate::vector_bit::VectorBit;
use std::ops::Index;

impl Index<usize> for VectorBit {

    type Output = u8;

    /// return the value of v\[bit_index\]
    /// this function is a syntax sugar for [`VectorBit::access()`]
    ///
    /// # Panics
    ///
    /// see [`VectorBit::access()`]
    #[inline(always)]
    fn index(&self, bit_index: usize) -> &Self::Output {
        const ZERO: u8 = 0;
        const ONE:  u8 = 1;
        return if self.access(bit_index) != 0 { &ONE } else { &ZERO }
    }

}
