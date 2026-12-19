use std::clone::Clone;
use crate::vector_bit::VectorBit;

impl Clone for VectorBit {
    fn clone(&self) -> Self {
        return self.dup();
    }
}
