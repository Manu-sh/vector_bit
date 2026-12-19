use crate::vector_bit::VectorBit;

impl From<&String> for VectorBit {
    fn from(s: &String) -> Self {
        let mut this = Self::new();
        this.resize(s.len()); // this is the len in bytes.. so may be bigger if s contains utf8 that are evaluated as truly value

        for ch in s.chars() {
            this.push((ch as u32 - '0' as u32) as u8);
        }

        return this
    }
}

impl From<&str> for VectorBit {
    fn from(s: &str) -> Self {
        return Self::from(&s.to_string());
    }
}
