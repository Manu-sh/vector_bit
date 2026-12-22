use crate::vector_bit::VectorBit;
use std::ops::AddAssign;

impl AddAssign for VectorBit {

    /// concatenate 2 VectorBit (fine-tuned)
    ///
    /// `vbit_a += vbit_b;`
    ///
    /// # Panics
    /// when `rhs` and `self` share the same internal buffer (`self.v`)
    /// for example if you type `vbit_a += vbit_a`
    /// this shouldn't happen normally
    ///
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.cat(&rhs);
        return;
    }
}

/*
impl AddAssign<u8> for VectorBit {

    #[inline(always)]
    fn add_assign(&mut self, rhs: u8) {
        self.push_all(&rhs, size_of::<u8>() * 8);
    }
}
*/

impl AddAssign<&VectorBit> for VectorBit {

    /// concatenate 2 VectorBit (fine-tuned)
    ///
    /// `vbit_a += &vbit_b;`
    ///
    /// # Panics
    /// when `rhs` and `self` share the same internal buffer (`self.v`)
    /// for example if you type `vbit_a += vbit_a`
    /// this shouldn't happen normally
    ///
    #[inline(always)]
    fn add_assign(&mut self, rhs: &Self) {
        self.cat(&rhs);
    }
}

impl AddAssign<&mut VectorBit> for VectorBit {

    /// concatenate 2 VectorBit (fine-tuned)
    ///
    /// `vbit_a += &mut vbit_b;`
    ///
    /// # Panics
    /// when `rhs` and `self` share the same internal buffer (`self.v`)
    /// for example if you type `vbit_a += vbit_a`
    /// this shouldn't happen normally
    #[inline(always)]
    fn add_assign(&mut self, rhs: &mut Self) {
        self.cat(&rhs);
    }

}
