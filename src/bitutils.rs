#[cfg(test)]
mod test;

/// return how many bytes you need to store an amount of bits
/// NB. this function return at least **1**
///
/// ex. 9 bit requires 2 byte -> byte_required(9) -> 2
///
/// # Examples
///
/// ```text
/// byte_required(0) -> 1
/// byte_required(8) -> 1
///
/// byte_required(9)  -> 2
/// byte_required(16) -> 2
///
/// byte_required(17) -> 3
///
/// ...
/// ```
#[inline(always)]
pub fn bytes_required(bits: usize) -> usize {
    //((($bits) == 0) as u8) + $crate::ceil_div8!($bits) // same of: return bits == 0 ? 1 : ceil_div(bits, 8);
    return if bits == 0 { 1 } else { ceil_div8(bits) };
}


/// intended to use on u8 lvalue turn on a bit (set to 1)
///
/// # Arguments
///
/// * `$byte` - an unsigned lvalue of at least 1 byte
/// * `$i`    - an index between 0-7 (inclusive)
#[macro_export]
macro_rules! set_bit {
    ($byte: expr, $i: expr) => {{
        debug_assert!(($i) < 8);
        ($byte) |= (1 << (7-($i)));
    }};
}

/// intended to use on u8 lvalue turn off a bit (set to 0)
///
/// # Arguments
///
/// * `$byte` - an unsigned lvalue of at least 1 byte
/// * `$i`    - an index between 0-7 (inclusive)
#[macro_export]
macro_rules! clear_bit {
    ($byte: expr, $i: ident) => {{
        debug_assert!(($i) < 8);
        ($byte) &= !(1 << (7-($i))); //($byte) &= ~(1 << (7-($i)));
    }};
}

/// helper to cut away the padding bits
/// this is like the ''.substr(0, bit_length) method but for binary,
/// valid ranges for bit_length is 1-8
///
/// # Safety
/// safe when bit_length is between 1-8 (inclusive)
///
/// ```text
/// take_few_bits(0b11110101, 4) -> 1111
/// take_few_bits(0b10110101, 4) -> 1011
/// ```
///
// helper to cut away the padding bits: data >> (8 - to_extract));
// C11 (6.5.7) If the value of the right operand is negative or is greater than or equal to the width in bits of the promoted left operand,
// the behavior is undefined.
#[inline(always)]
pub fn take_few_bits(byte: u8, bit_length: u8) -> u8 {
    debug_assert!( bit_length <= 8 && bit_length > 0 ); // shifting more than 8 bit is UB also if the type is unsigned
    return byte >> (8 - bit_length); // TODO: possible fix: bit_length &= (8 - bit_length) //  n &= sizeof(byte)*8-1;
}


/// change the bits of a memory area
///
/// # Safety
/// safe when the size in bytes of `v` >= `(bit_index + 1) / 8`
/// you can't access the bit_index 8 if v is 1 byte
///
/// # Examples
///
/// ```ignore
/// let mut v: [u8; 1] = [ 0b1111_0000u8 ];
/// let mut p: *mut u8 = v.as_mut_ptr();
/// assign_bit(p, 7, 1); // valid
/// v[0]                 // 0b1111_0001u8
/// ```
///
#[inline(always)]
pub unsafe fn assign_bit(v: *mut u8, bit_index: usize, value: u8) {

    let byte_idx = bit_index >> 3;
    let bit = bit_index & 7;

    unsafe {
        let p = v.add(byte_idx);
        return if value != 0 { set_bit!(*p, bit); } else { clear_bit!(*p, bit); }
    }
}

/// access the bits of a memory area
///
/// # Safety
/// safe when the size in bytes of `v` >= `(bit_index + 1) / 8`
/// you can't access the bit_index 8 if v is 1 byte
///
/// # Examples
///
/// ```ignore
/// // invalid use case
/// let mut v: [u8; 1] = [ 0b1111_0000u8 ];
/// let mut p: *mut u8 = v.as_mut_ptr();
/// access_bit(p, 8); // UB
/// ```
///
#[inline(always)]
pub unsafe fn access_bit(v: *const u8, bit_index: usize) -> bool {
    let byte_idx = bit_index >> 3;
    let byte = unsafe { *v.add(byte_idx) };
    ((byte >> (7 - (bit_index & 7))) & 1) != 0
}


// same of (int)ceil(x/8.) -> same of ceil_div(x, 8)
// but faster
#[inline(always)]
fn ceil_div8(num: usize) -> usize {
    return (num + 7) >> 3;
}


#[allow(dead_code)]
fn as_bytes<T>(v: &mut [T]) -> &mut [u8] {
    return unsafe {
        std::slice::from_raw_parts_mut(
            v.as_mut_ptr().cast::<u8>(),
            std::mem::size_of_val(v), // size_of::<T>() -> questo non va bene perché ci vuole v.len() * sizeof::<u8>()
        )
    }
}
