use std::cmp::PartialEq;

use crate::vector_bit::VectorBit;

impl PartialEq for VectorBit {
    fn eq(&self, other: &Self) -> bool {
        return self.equal(other);
    }
}
