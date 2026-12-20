use crate::vector_bit::VectorBit;

impl std::fmt::Display for VectorBit {

    #[inline(always)]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f.write_str(&self.to_s()) // Display costruito sopra il tuo metodo
    }
}
