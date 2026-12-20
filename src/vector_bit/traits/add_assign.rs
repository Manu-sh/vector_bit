use crate::vector_bit::VectorBit;
use std::ops::AddAssign;

impl AddAssign for VectorBit {

    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        self.cat(&rhs);
        return;
    }
}

impl AddAssign<u8> for VectorBit {

    #[inline(always)]
    fn add_assign(&mut self, rhs: u8) {
        self.push_all(&rhs, size_of::<u8>() * 8);
    }
}


impl AddAssign<&VectorBit> for VectorBit {

    #[inline(always)]
    fn add_assign(&mut self, rhs: &Self) {
        self.cat(rhs);
    }
}

impl AddAssign<&mut VectorBit> for VectorBit {

    #[inline(always)]
    fn add_assign(&mut self, rhs: &mut Self) {
        self.cat(rhs);
    }
}
