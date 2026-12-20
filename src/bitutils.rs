#[cfg(test)]
mod test;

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

#[macro_export]
macro_rules! take_few_bits {
    ($byte: expr, $bit_length: expr) => {{
        assert!( ($bit_length) <= 8 && ($bit_length) > 0 ); // shifting more than 8 bit is UB also if the tipe is unsigned
        ($byte) >> 8 - ($bit_length) // TODO: possible fix: bit_length &= (8 - bit_length) //  n &= sizeof(byte)*8-1;
    }};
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
