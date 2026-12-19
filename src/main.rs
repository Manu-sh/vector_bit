use vector_bit::vector_bit::VectorBit;

fn main() {

    let mut vbit = VectorBit::from(&"01100".to_string());

    assert!(vbit.len() == 5);
    assert!(vbit.access(0) == 0);
    assert!(vbit.access(1) == 1);
    assert!(vbit.access(2) == 1);
    assert!(vbit.access(3) == 0);
    assert!(vbit.access(5) == 0);

    println!("\"{}\"", vbit);

    assert!(vbit == VectorBit::from(&"01100".to_string()));

    for bit in vbit.iter() {
        println!("bit={}", bit);
    }

    /*
    let mut v: [u8; 50] = [0; 50];

    unsafe {
        vector_bit::bitutils::assign_bit(v.as_mut_ptr(), 1, 1);
        vector_bit::bitutils::assign_bit(v.as_mut_ptr(), 50 * 8 - 1, 1);
    }
    println!("{:08b}", v[0]);
    println!("{:08b}", v[49]);
    */

}


/*
let mut x = 0u8;
x.set_bit(1);
assert_eq!(x, 0b0100_0000);
pub trait BitIndexable {
    fn set_bit(&mut self, i: u8);
    fn clear_bit(&mut self, i: u8);
}

impl BitIndexable for u8 {

    fn set_bit(&mut self, i: u8) {
        assert!(i < 8);
        *self |= 1 << (7-i);
    }

    fn clear_bit(&mut self, i: u8) {
        assert!(i < 8);
        *self &= !(1 << (7-i));
    }

}
*/
