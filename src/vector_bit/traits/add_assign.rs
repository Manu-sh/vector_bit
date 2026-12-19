use std::ops::AddAssign;
use crate::vector_bit::VectorBit;

impl AddAssign for VectorBit {
    fn add_assign(&mut self, rhs: Self) {
        self.cat(&rhs);
        return;
    }
}

impl AddAssign<u8> for VectorBit {
    fn add_assign(&mut self, rhs: u8) {
        self.push_all(&rhs, size_of::<u8>() * 8);
    }
}

/*
impl AddAssign<&VectorBit> for VectorBit {
    fn add_assign(&mut self, rhs: &Self) {
        self.cat(rhs);
    }
}

impl AddAssign<&mut VectorBit> for VectorBit {
    fn add_assign(&mut self, rhs: &mut Self) {
        self.cat(rhs);
    }
}
*/
