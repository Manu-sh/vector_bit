
use crate::bitutils;

// use super::*;   // importa tutto ciò che è visibile nel modulo padre
// use crate::bitutils::*;

#[test]
fn bytes_required_test() {
    assert_eq!(bitutils::bytes_required(0), 1);
    assert_eq!(bitutils::bytes_required(8), 1);
    assert_eq!(bitutils::bytes_required(9), 2);
    assert_eq!(bitutils::bytes_required(16), 2);
    assert_eq!(bitutils::bytes_required(17), 3);
}

#[test]
fn take_few_bits_test() {
    assert_eq!(bitutils::take_few_bits(0b1111_0101, 4), 0b1111);
    assert_eq!(bitutils::take_few_bits(0b1011_0101, 4), 0b1011);

    assert_eq!(bitutils::take_few_bits(0b1111_0101, 8), 0b1111_0101);
    assert_eq!(bitutils::take_few_bits(0b1111_0101, 6), 0b1111_01);
}


#[test]
fn assign_bit_test() {
    unsafe {
        let mut v: [u8; 50] = [0; 50];

        bitutils::assign_bit(v.as_mut_ptr(), 1, 1);

        let rust_borrow_check_is_trash = v.len() * 8 - 1;
        bitutils::assign_bit(v.as_mut_ptr(), rust_borrow_check_is_trash, 1);

        assert_eq!(v[0],  0b0100_0000);
        assert_eq!(v[v.len() - 1], 0b0000_0001);

        bitutils::assign_bit(v.as_mut_ptr(), 0, 1);
        assert_eq!(v[0],  0b1100_0000);
    }
}


#[test]
fn access_bit_test() {

    unsafe {
        let mut v: [u8; 50] = [0; 50];
        v[0] = 0b0100_0000;
        v[v.len() - 1] = 0b0000_0001;

        assert_eq!(bitutils::access_bit(v.as_ptr(), 0), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 1), true);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 2), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 3), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 4), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 5), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 6), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 7), false);


        assert_eq!(bitutils::access_bit(v.as_ptr(), 399), true);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 398), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 397), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 396), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 395), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 394), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 393), false);
        assert_eq!(bitutils::access_bit(v.as_ptr(), 392), false);
    }
}


#[test]
fn assign_bit_test2() {
    unsafe {
        let mut v: [u32; 2] = [0; 2];

        let p = bitutils::as_bytes(&mut v);
        bitutils::assign_bit(p.as_mut_ptr(), 1, 1);
        bitutils::assign_bit(p.as_mut_ptr(), 62, 1);

        assert_eq!(v[0], 0b01000000_00000000_00000000_00000000_u32.to_be());
        assert_eq!(v[1], 0b00000000_00000000_00000000_00000010_u32.to_be());
    }
}
