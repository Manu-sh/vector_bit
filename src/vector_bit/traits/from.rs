use crate::vector_bit::VectorBit;

impl From<&str> for VectorBit {

    /// convert a &str into a VectorBit,
    /// every byte into &str is evaluated as trutly when != '0' and falsy when '0'
    ///
    /// `from("abc011") -> 111011`
    ///
    /// # Panics
    /// when OOM, for details see: [`VectorBit::new()`] [`VectorBit::resize()`] [`VectorBit::push()`] and [`str::bytes()`]
    #[inline]
    fn from(s: &str) -> Self {
        let mut this = Self::new();
        this.resize(s.len()); // this is the len in bytes.. so may be bigger if s contains utf8 that are evaluated as truly value

        for ch in s.bytes() {
            this.push((ch as u32 - '0' as u32) as u8);
        }

        return this
    }
}


impl From<&String> for VectorBit {

    #[inline(always)]
    fn from(s: &String) -> Self {
        return Self::from(&s[..]);
    }
}
