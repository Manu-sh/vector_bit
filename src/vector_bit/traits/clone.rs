use crate::vector_bit::VectorBit;
use std::clone::Clone;

impl Clone for VectorBit {

    #[inline(always)]
    fn clone(&self) -> Self {
        return self.dup();
    }
}
