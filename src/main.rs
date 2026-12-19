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

    assign_bit(&mut v, 1, true);
    assign_bit(&mut v, 50 * 8 - 1, true);
    println!("{:08b}", v[0]);
    println!("{:08b}", v[49]);
    */
}
