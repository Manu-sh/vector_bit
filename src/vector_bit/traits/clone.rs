use crate::vector_bit::VectorBit;
use std::clone::Clone;

impl Clone for VectorBit {
    fn clone(&self) -> Self {
        return self.dup();
    }
}
