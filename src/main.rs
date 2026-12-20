use vector_bit::vector_bit::VectorBit;

fn main() {

    let moved = VectorBit::from(&"01100".to_string());
    let vbit = moved;

    assert!(vbit.len() == 5);
    assert!(vbit[0] == 0);
    assert!(vbit[1] == 1);
    assert!(vbit[2] == 1);
    assert!(vbit[3] == 0);
    assert!(vbit[4] == 0);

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
