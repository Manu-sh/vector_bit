use crate::vector_bit::VectorBit;
use std::cmp::PartialEq;

impl PartialEq for VectorBit {

    /// compare 2 VectorBit in an efficient way
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        return self.equal(other);
    }
}
