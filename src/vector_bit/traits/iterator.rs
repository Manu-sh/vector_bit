use crate::vector_bit::VectorBit;

pub struct VectorBitIterator<'a> {
    owner: &'a VectorBit,
    idx: usize,
}

impl<'a> Iterator for VectorBitIterator<'a> {

    type Item = u8;

    #[inline(always)]
    fn next(&mut self) -> Option<u8> {
        if self.idx >= self.owner.len() { return None; }
        let v = unsafe { self.owner.access_unsafe(self.idx) };
        self.idx += 1;
        return Some(v);
    }

    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.owner.len() - self.idx;
        return (rem, Some(rem));
    }
}


impl<'a> IntoIterator for &'a mut VectorBit {

    type Item = u8;
    type IntoIter = VectorBitIterator<'a>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        return VectorBitIterator { owner: self, idx: 0 };
    }

}

impl<'a> IntoIterator for &'a VectorBit {

    type Item = u8;
    type IntoIter = VectorBitIterator<'a>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        return VectorBitIterator { owner: self, idx: 0 };
    }
}


impl VectorBit {

    #[inline(always)]
    pub fn iter(&self) -> VectorBitIterator<'_> {
        return VectorBitIterator { owner: self, idx: 0 };
    }

    #[inline(always)]
    pub fn iter_mut(&mut self) -> VectorBitIterator<'_> {
        return VectorBitIterator { owner: self, idx: 0 };
    }
}
