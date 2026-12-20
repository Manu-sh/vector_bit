use crate::vector_bit::VectorBit;
use std::cmp::PartialEq;

impl PartialEq for VectorBit {

    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        return self.equal(other);
    }
}
