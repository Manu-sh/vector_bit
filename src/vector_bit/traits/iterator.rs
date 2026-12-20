use crate::vector_bit::VectorBit;

pub struct VectorBitIterator<'a> {
    owner: &'a VectorBit,
    pos: usize,
}

impl<'a> Iterator for VectorBitIterator<'a> {

    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        if self.pos >= self.owner.len() { return None; }
        let v = unsafe { self.owner.access_unsafe(self.pos) };
        self.pos += 1;
        Some(v)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.owner.len() - self.pos;
        (rem, Some(rem))
    }
}


impl VectorBit {

    pub fn iter(&self) -> VectorBitIterator<'_> {
        return VectorBitIterator { owner: self, pos: 0 }
    }

}
