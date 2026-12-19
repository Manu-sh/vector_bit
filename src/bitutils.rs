/*
#[macro_export]
macro_rules! ceil_div8 {
    ($num: expr) => {
        (($num) + 7) >> 3
    };
}

#[macro_export]
macro_rules! bytes_required {
    ($bits: expr) => {
        //((($bits) == 0) as u8) + $crate::ceil_div8!($bits) // same of: return bits == 0 ? 1 : ceil_div(bits, 8);
        if $bits == 0 { 1 } else { $crate::ceil_div8!($bits) }
    };
}

*/

// same of (int)ceil(x/8.) -> same of ceil_div(x, 8)
#[inline]
pub fn ceil_div8(num: usize) -> usize {
    return (num + 7) >> 3;
}

// es. 9 bit requires 2 byte -> byte_required(9) -> 2
// this function return at least 1
#[inline]
pub fn bytes_required(bits: usize) -> usize {
    return if bits == 0 { 1 } else { ceil_div8(bits) };
}



#[macro_export]
macro_rules! set_bit {
    ($byte: expr, $i: expr) => {{
        assert!(($i) < 8);
        ($byte) |= (1 << (7-($i)));
    }};
}


#[macro_export]
macro_rules! clear_bit {
    ($byte: expr, $i: expr) => {{
        assert!(($i) < 8);
        //($byte) &= ~(1 << (7-($i)));
        ($byte) &= !(1 << (7-($i)));
    }};
}



// helper to cut away the padding bits: data >> (8 - to_extract));
// this is like the ''.substr(0, bit_length) method but for binary,
// valid ranges for bit_length is 1-8
// take_few_bits(0b11110101, 4) -> 1111
// take_few_bits(0b10110101, 4) -> 1011

// C11 (6.5.7) If the value of the right operand is negative or is greater than or equal to the width in bits of the promoted left operand,
//  the behavior is undefined.
/*
#[macro_export]
macro_rules! take_few_bits {
    ($byte: expr, $bit_length: expr) => {{
        assert!( ($bit_length) <= 8 && ($bit_length) > 0 ); // shifting more than 8 bit is UB also if the tipe is unsigned
        ($byte) >> 8 - ($bit_length) // TODO: possible fix: bit_length &= (8 - bit_length) //  n &= sizeof(byte)*8-1;
    }};
}
*/

#[inline]
pub fn take_few_bits(byte: u8, bit_length: u8) -> u8 {
    assert!( bit_length <= 8 && bit_length > 0 ); // shifting more than 8 bit is UB also if the type is unsigned
    return byte >> 8 - bit_length; // TODO: possible fix: bit_length &= (8 - bit_length) //  n &= sizeof(byte)*8-1;
}

#[inline]
pub unsafe fn assign_bit(v: *mut u8, bit_index: usize, value: u8) {

    let byte_idx = bit_index >> 3;
    let bit = bit_index & 7;

    unsafe {
        let p = v.add(byte_idx);
        return if value != 0 { set_bit!(*p, bit); } else { clear_bit!(*p, bit); }
    }
}

#[inline]
pub unsafe fn access_bit(v: *const u8, bit_index: usize) -> bool {
    let byte_idx = bit_index >> 3;
    let byte = unsafe { *v.add(byte_idx) };
    ((byte >> (7 - (bit_index & 7))) & 1) != 0
}


#[allow(dead_code)]
pub fn as_bytes<T>(v: &mut [T]) -> &mut [u8] {
    return unsafe {
        std::slice::from_raw_parts_mut(
            v.as_mut_ptr().cast::<u8>(),
            std::mem::size_of_val(v), // size_of::<T>() -> questo non va bene perché ci vuole v.len() * sizeof::<u8>()
        )
    }
}




#[cfg(test)]
mod tests {
    //use super::*;   // importa tutto ciò che è visibile nel modulo padre

    use crate::bitutils::as_bytes;

    #[test]
    fn bytes_required_test() {
        assert_eq!(super::bytes_required(0), 1);
        assert_eq!(super::bytes_required(8), 1);
        assert_eq!(super::bytes_required(9), 2);
        assert_eq!(super::bytes_required(16), 2);
        assert_eq!(super::bytes_required(17), 3);
    }

    #[test]
    fn take_few_bits_test() {
        assert_eq!(super::take_few_bits(0b1111_0101, 4), 0b1111);
        assert_eq!(super::take_few_bits(0b1011_0101, 4), 0b1011);

        assert_eq!(super::take_few_bits(0b1111_0101, 8), 0b1111_0101);
        assert_eq!(super::take_few_bits(0b1111_0101, 6), 0b1111_01);
    }


    #[test]
    fn assign_bit_test() {
        unsafe {
            let mut v: [u8; 50] = [0; 50];

            super::assign_bit(v.as_mut_ptr(), 1, 1);

            let rust_borrow_check_is_trash = v.len() * 8 - 1;
            super::assign_bit(v.as_mut_ptr(), rust_borrow_check_is_trash, 1);

            assert_eq!(v[0],  0b0100_0000);
            assert_eq!(v[v.len() - 1], 0b0000_0001);

            super::assign_bit(v.as_mut_ptr(), 0, 1);
            assert_eq!(v[0],  0b1100_0000);
        }
    }


    #[test]
    fn access_bit_test() {

        unsafe {
            let mut v: [u8; 50] = [0; 50];
            v[0] = 0b0100_0000;
            v[v.len() - 1] = 0b0000_0001;

            assert_eq!(super::access_bit(v.as_ptr(), 0), false);
            assert_eq!(super::access_bit(v.as_ptr(), 1), true);
            assert_eq!(super::access_bit(v.as_ptr(), 2), false);
            assert_eq!(super::access_bit(v.as_ptr(), 3), false);
            assert_eq!(super::access_bit(v.as_ptr(), 4), false);
            assert_eq!(super::access_bit(v.as_ptr(), 5), false);
            assert_eq!(super::access_bit(v.as_ptr(), 6), false);
            assert_eq!(super::access_bit(v.as_ptr(), 7), false);


            assert_eq!(super::access_bit(v.as_ptr(), 399), true);
            assert_eq!(super::access_bit(v.as_ptr(), 398), false);
            assert_eq!(super::access_bit(v.as_ptr(), 397), false);
            assert_eq!(super::access_bit(v.as_ptr(), 396), false);
            assert_eq!(super::access_bit(v.as_ptr(), 395), false);
            assert_eq!(super::access_bit(v.as_ptr(), 394), false);
            assert_eq!(super::access_bit(v.as_ptr(), 393), false);
            assert_eq!(super::access_bit(v.as_ptr(), 392), false);
        }
    }


    #[test]
    fn assign_bit_test2() {
        unsafe {
            let mut v: [u32; 2] = [0; 2];

            let p = as_bytes(&mut v);
            super::assign_bit(p.as_mut_ptr(), 1, 1);
            super::assign_bit(p.as_mut_ptr(), 62, 1);

            assert_eq!(v[0], 0b01000000_00000000_00000000_00000000_u32.to_be());
            assert_eq!(v[1], 0b00000000_00000000_00000000_00000010_u32.to_be());
        }
    }



}
