use crate::vector_bit::VectorBit;
use std::clone::Clone;

impl Clone for VectorBit {

    /// return a deep-copy (fine-tuned)
    ///`vbit.clone()`
    ///
    /// # Panics
    ///
    /// OOM see [`VectorBit::resize()`]
    #[inline(always)]
    fn clone(&self) -> Self {
        return self.dup();
    }
}
