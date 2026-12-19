use libc::{c_void, malloc, realloc, free, memcpy, memcmp};
use std::ops::{Index, AddAssign};
use std::cmp::PartialEq;
use std::clone::Clone;

use crate::{bitutils, bytes_required, take_few_bits};

const VECTOR_BIT_DEFAULT_BIT_CAPACITY: usize = 8;


#[derive(Default)]
pub struct VectorBit {
    bit_capacity: usize,
    bit_idx:      usize,
    v: *mut       u8 // std::ptr::null_mut()
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ErrMsg {}

impl ErrMsg {
    pub const OOM: &'static str = "out of memory, no more memory?";
}


impl VectorBit {

    pub fn new() -> Self {
        let mut this = Self::default();

        this.v = unsafe { malloc(bytes_required!(VECTOR_BIT_DEFAULT_BIT_CAPACITY)) as *mut u8 };
        if this.v.is_null() {
            panic!("{}", ErrMsg::OOM);
        }

        this.bit_capacity = VECTOR_BIT_DEFAULT_BIT_CAPACITY.into();
        return this
    }

    pub fn from(s: &String) -> Self {

        let mut this = Self::new();
        this.resize(s.len()); // this is the len in bytes.. so may be bigger if s contains utf8 that are evaluated as truly value

        for ch in s.chars() {
            this.push((ch as u32 - '0' as u32) as u8);
        }

        return this
    }


    #[inline] pub fn len(&self)      -> usize { return self.bit_idx      }
    #[inline] pub fn capacity(&self) -> usize { return self.bit_capacity } // capacity in bit
    #[inline] pub fn empty(&self)    -> bool  { return self.bit_idx == 0 }

    pub fn resize(&mut self, bit_len: usize) {

        let byte_capacity = bytes_required!(bit_len);
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, byte_capacity) as *mut u8 };

        if nv.is_null() {
            panic!("{}", ErrMsg::OOM);
        }

        self.v = nv;
        self.bit_capacity = byte_capacity * 8;
        self.bit_idx = if self.bit_idx >= bit_len { bit_len } else { self.bit_idx };
    }


    #[inline] pub fn clear(&mut self) { self.bit_idx = 0 }

    #[inline]
    pub fn data(&self) -> &mut [u8] {
        return unsafe { std::slice::from_raw_parts_mut(self.v, self.len()) };
    }

    pub fn assign(&mut self, bit_index: usize, value: u8) {
        //bitutils::assign_bit(self.data(), bit_index, value)
        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    pub fn access(&self, bit_index: usize) -> u8 {
        //return bitutils::access_bit(self.data(), bit_index)
        unsafe { return bitutils::access_bit(self.v, bit_index) as u8 }
    }


    #[inline]
    pub fn fast_pop(&mut self) {
        self.bit_idx -= (self.bit_idx > 0) as usize; // same of: bit_idx -= bit_idx > 0 ? 1 : 0
    }

    // the back bit, if self is empty the result is undefined
    #[inline]
    pub fn back(&self) -> u8 {
        return self.access(self.last_bit_idx());
    }


    pub fn push(&mut self, value: u8) {

        assert!(self.bit_idx <= self.bit_capacity - 1);

        if self.bit_idx == self.bit_capacity-1 { // if (UNLIKELY(self->bit_idx >= self->bit_capacity-1)) {
            assert!(self.bit_capacity != <usize>::MAX);
            self.growth(self.bit_capacity * 2); // doubling the bit capacity
        }

        self.assign(self.bit_idx, value);
        self.bit_idx += 1;
    }

    /* it doesn't check if vector is empty so you MUST check it calling vector_bit_isempty() */
    pub fn pop(&mut self) -> u8 {

        self.bit_idx -= 1;
        let ret: u8 = self.access(self.bit_idx);

        /* doubling-halving: growDown */
        if (self.bit_capacity >> 5) > self.bit_idx { // if (UNLIKELY(self->bit_capacity / (4 * 8) > self->bit_idx)) {

            let byte_capacity: usize = bytes_required!(self.bit_capacity / 2); // halving the bit capacity
            let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, byte_capacity) as *mut u8 };

            if nv.is_null() {
                return ret;/* do nothing */
            }

            self.v = nv;
            self.bit_capacity = byte_capacity * 8;
        }

        return ret;
    }


    pub fn equal(&self, other: &Self) -> bool {

        // same length
        if self.len() != other.len() {
            return false;
        }

        // same back-byte
        if self.back_byte_without_padding() != other.back_byte_without_padding() {
            return self.len() != 0; // there could be 2 elements both of size 0 uninitialized
        }

        // this value can be zero and memcpy doesn't like it, at this point we already checked that back_byte() is the same for both
        if self.effective_byte_size() <= 1 {
            return true;
        }

        // we can safely use memcpy since both vector have the same length and this is a number >= 2
        return unsafe { memcmp(self.v as *const c_void, other.v as *const c_void, self.effective_byte_size() - 1) == 0 }; // -1 to skip the back_byte already evaluated and that could contain padding bits (garbage)
    }

    pub fn iter(&self) -> VectorBitIterator<'_> {
        return VectorBitIterator { owner: self, pos: 0 }
    }


    // TODO: ritornare un optional della minchia
    // deep copy
    fn dup(&self) -> Self {

        let mut clone = VectorBit::new();
        clone.resize(self.bit_capacity);

        clone.bit_idx = self.bit_idx;

        unsafe {
            memcpy(
                clone.v as *mut c_void,
                self.v as *const c_void,
                self.effective_byte_size()
            );
        }

        return clone;
    }



}




#[allow(dead_code)]
impl VectorBit {

    // vector_bit_effective_byte_size
    // how many bytes you effectively need to store the amount of bits that vector_bit actually contains
    // 0 if no bits are stored
    #[inline]
    fn effective_byte_size(&self) -> usize {
        let len = self.len();
        return if len == 0 { 0 } else { bytes_required!(len) };
    }

    // FUNCTION TO DEAL WITH UNDERLING MEMORY
    #[inline]
    fn has_padding_bits(&self) -> bool {
        return self.bit_idx & 7 != 0;
    }

    #[inline]
    fn byte_capacity(&self) -> usize {
        return bytes_required!(self.bit_capacity);
    }

    #[inline]
    fn last_bit_idx(&self) -> usize {
        return self.bit_idx - (self.bit_idx != 0) as usize // same of: m_bit_idx == 0 ? m_bit_idx : m_bit_idx-1
    }

    #[inline]
    fn last_element_byte_idx(&self) -> usize {

        // self->bit_idx point to the next unused bit
        // if we have 8 bit stored his value is 8 but the last element is stored into this[7]

        let tmp: usize = self.effective_byte_size();
        return tmp - (tmp != 0) as usize; // same of: effective_byte_size() == 0 ? 0 : effective_byte_size() - 1;
    }

    #[inline]
    fn vector_bit_back(&self) -> u8 {
        assert!(self.empty() == false);
        return self.access( self.last_bit_idx() );
    }


    // how many padding bits you have, es. i have 5 bit into self and i have 3 bit of padding (obv you cannot allocate a single bit you have to allocate a byte)
    #[inline]
    fn padding_bits(&self) -> u8 {
        return if self.has_padding_bits() { 8 - (self.bit_idx & 7) as u8 } else { 0 }
    }

    // never null, return the back byte including padding bits or a block with meaningless bits
    // es. you have 14 bit stored into a v of 256 bit capacity, this function return &v[1]
    // these function are useful when you have to deal with memory to make copy with memcpy etc.
    #[inline]
    fn back_byte(&self) -> *mut u8 {
        assert!(self.len() > 0);
        return unsafe { self.v.add(self.last_element_byte_idx()) };
    }

    // cut away the padding bits from the last byte & return the last byte
    #[inline]
    fn back_byte_without_padding(&self) -> u8 {
        let back_byte_with_padding_bits: u8 = unsafe { *self.back_byte() };
        return if self.has_padding_bits() { take_few_bits!(back_byte_with_padding_bits, 8-self.padding_bits()) } else { back_byte_with_padding_bits }; // x&7 -> bit_length()%8
    }

    fn expand_of(&mut self, nbits: usize) {

        // self->bit_idx <= self->bit_capacity-1
        let new_sz_bits = self.len() + nbits + 1;
        self.growth(new_sz_bits);
    }

    fn cat(&mut self, src: &Self) -> &mut Self {
        self.push_all(src.v, src.len());
        return self;
    }

    // src must not be self->src
    fn push_all(&mut self, src: *const u8, bit_length: usize) -> bool { unsafe {

        if bit_length == 0 {
            return true;
        }

        // we are lucky 'cause we can block-copy
        if self.has_padding_bits() == false { // if (this->bit_length() % 8 == 0)

            // if bit_length is not a multiple of 8, it's not a problem because the minimum addressable unit is 1 byte.
            // or more, so we can be sure that if bit_length were 9, there would be 2 bytes and not 1 byte.

            let old_sz_bytes = self.effective_byte_size();
            self.expand_of(bit_length);

            assert!(src != self.v);  // non dovrebbe mai succedere, eventualmente se &o == this usare memmove()

            let dst: *const u8 = self.v.add(old_sz_bytes);

            #[cfg(debug_assertions)]
            {
                let end: *const u8 = self.v.add(self.capacity());
                assert!(dst.add(bytes_required!(bit_length)) <= end); // this mean the next memcpy is safe
            }

            memcpy(
                dst as *mut c_void,
                src as *const c_void,
                bytes_required!(bit_length),
            );


            self.bit_idx += bit_length; // due the +1 bit i can do this

            assert!(self.bit_idx <= self.bit_capacity-1);
            return true;
        }

        let mut i: usize = 0;
        while i < bit_length {
            let bit_value = bitutils::access_bit(src, i) as u8;
            self.push(bit_value); // TODO: se fallisce ci faccio poco
            i += 1;
        }

        return true;

    }}

    // enlarge the vector capacity if needed
    fn growth(&mut self, bit_len: usize) {

        if self.bit_capacity-1 > bit_len {
            return;
        }

        let byte_capacity: usize = bytes_required!(bit_len);
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, byte_capacity) as *mut u8 };

        if nv.is_null() {
            panic!("{}", ErrMsg::OOM);
        }

        self.v = nv;
        self.bit_capacity = byte_capacity * 8;
    }

    fn to_s(&self) -> String {

        let blen = self.len();

        let mut buf: Vec<u8> = Vec::with_capacity(self.len());
        let mut i: usize = 0;
        while i < blen {
            buf.push(b'0' + self.access(i) as u8);
            i += 1;
        }

        return String::from_utf8(buf).expect("ASCII è UTF-8 valido");
    }

}

impl Index<usize> for VectorBit {

    type Output = u8;

    fn index(&self, bit_index: usize) -> &Self::Output {
        const ZERO: u8 = 0;
        const ONE:  u8 = 1;
        return if self.access(bit_index) != 0 { &ONE } else { &ZERO }
    }
}

impl PartialEq for VectorBit {
    fn eq(&self, other: &Self) -> bool {
        return self.equal(other);
    }
}

impl From<&String> for VectorBit {
    fn from(s: &String) -> Self {
        return Self::from(s);
    }
}

impl AddAssign for VectorBit {
    fn add_assign(&mut self, rhs: Self) {
        self.cat(&rhs);
        return;
    }
}

/*
impl AddAssign<&VectorBit> for VectorBit {
    fn add_assign(&mut self, rhs: &Self) {
        self.cat(rhs);
    }
}

impl AddAssign<&mut VectorBit> for VectorBit {
    fn add_assign(&mut self, rhs: &mut Self) {
        self.cat(rhs);
    }
}
*/

impl AddAssign<u8> for VectorBit {
    fn add_assign(&mut self, rhs: u8) {
        self.push_all(&rhs, size_of::<u8>() * 8);
    }
}

impl Clone for VectorBit {
    fn clone(&self) -> Self {
        return self.dup();
    }
}

impl std::fmt::Display for VectorBit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return f.write_str(&self.to_s()) // Display costruito sopra il tuo metodo
    }
}

pub struct VectorBitIterator<'a> {
    owner: &'a VectorBit,
    pos: usize,
}

impl<'a> Iterator for VectorBitIterator<'a> {

    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        if self.pos >= self.owner.len() { return None; }
        let v = self.owner.access(self.pos);
        self.pos += 1;
        Some(v)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.owner.len() - self.pos;
        (rem, Some(rem))
    }
}


impl Drop for VectorBit {

    fn drop(&mut self) {
        unsafe { free(self.v as *mut c_void); }
        self.v = std::ptr::null_mut();
        self.bit_capacity = 0;
        self.bit_idx = 0;
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_bit_empty_test() {
        let mut vct = VectorBit::new();

        assert!(vct.capacity() >= 8);

        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);

        vct.resize(12);
        assert_eq!(vct.len(), 0);
        assert!(vct.empty());

        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);

        vct.resize(1);
        assert!(vct.capacity() >= 8);
        assert_eq!(vct.len(), 0);
        assert!(vct.empty());

        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);

        // niente free: Drop di VectorBit chiama dealloc automaticamente
    }


    #[test]
    fn vector_bit_push_test() {
        let mut vct = VectorBit::new();

        // no realloc test
        for i in 1..=7u8 {
            vct.push(1);
            assert!(!vct.empty());

            assert_eq!(vct.last_bit_idx(), (i - 1) as usize);
            assert_eq!(vct.len(), i as usize);

            assert_eq!(vct.capacity(), 8);
            assert_eq!(vct.last_element_byte_idx(), 0);
            assert_eq!(vct.effective_byte_size(), 1);
            assert_eq!(vct.padding_bits(), 8 - i);

            assert_eq!(vct.access(vct.last_bit_idx()), 1);
            assert_eq!(vct.back(), 1);
        }

        // realloc test, inserting the 8th bit
        vct.push(1);

        assert!(!vct.empty());
        assert_eq!(vct.last_bit_idx(), 7);
        assert_eq!(vct.len(), 8);
        assert_eq!(vct.last_element_byte_idx(), 0);

        assert!(vct.capacity() >= 16);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 0);

        // 9 bit
        vct.push(1);

        assert!(!vct.empty());
        assert_eq!(vct.last_bit_idx(), 8);
        assert_eq!(vct.len(), 9);
        assert_eq!(vct.last_element_byte_idx(), 1);

        assert!(vct.capacity() >= 16);
        assert_eq!(vct.effective_byte_size(), 2);
        assert_eq!(vct.padding_bits(), 7);

        assert_eq!(vct.access(8), 1);
    }


    #[test]
    fn vector_bit_pop_test() {
        let mut vct = VectorBit::new();

        // push 0
        vct.push(0);
        assert_eq!(vct.access(0), 0);
        assert_eq!(vct.pop(), 0);

        assert!(vct.empty());
        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert!(vct.capacity() >= 8);
        assert_eq!(vct.effective_byte_size(), 0);
        assert!(vct.byte_capacity() >= 1);
        assert_eq!(vct.padding_bits(), 0);

        // push 1
        vct.push(1);
        assert_eq!(vct.access(0), 1);
        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 1);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert!(vct.capacity() >= 8);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 7);

        vct.clear();

        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert!(vct.capacity() >= 8);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);

        // push 8 bit
        for _ in 0..8 {
            vct.push(1);
        }

        for i in 0..8 {
            assert_eq!(vct.access(i), 1);
        }

        // push 9th bit
        vct.push(1);

        assert_eq!(vct.access(8), 1);
        assert_eq!(vct.last_bit_idx(), 8);
        assert_eq!(vct.len(), 9);
        assert_eq!(vct.last_element_byte_idx(), 1);
        assert!(vct.capacity() >= 16);
        assert_eq!(vct.effective_byte_size(), 2);
        assert_eq!(vct.padding_bits(), 7);

        // start removing every bit inserted
        assert_eq!(vct.pop(), 1); // remove 9th bit
        assert_eq!(vct.last_bit_idx(), 7);
        assert_eq!(vct.len(), 8);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 0);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 6);
        assert_eq!(vct.len(), 7);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 1);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 5);
        assert_eq!(vct.len(), 6);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 2);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 4);
        assert_eq!(vct.len(), 5);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 3);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 3);
        assert_eq!(vct.len(), 4);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 4);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 2);
        assert_eq!(vct.len(), 3);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 5);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 1);
        assert_eq!(vct.len(), 2);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 6);

        assert_eq!(vct.pop(), 1);
        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 1);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 1);
        assert_eq!(vct.padding_bits(), 7);

        assert_eq!(vct.pop(), 1); // remove the last bit
        assert!(vct.empty());
        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);

        // vct viene droppato qui (in C era vector_bit_free + new)

        let mut vct = VectorBit::new();
        vct.resize(9); // reserve space for 9 bits

        for _ in 0..9 {
            vct.push(1);
        }

        assert!(!vct.empty());
        assert_eq!(vct.last_bit_idx(), 8);
        assert_eq!(vct.len(), 9);
        assert_eq!(vct.last_element_byte_idx(), 1);
        assert_eq!(vct.effective_byte_size(), 2);
        assert_eq!(vct.padding_bits(), 7);
        assert!(vct.capacity() >= 16);

        // remove all elements except the last one
        let initial_len = vct.len();
        for i in (2..=initial_len).rev() {
            assert!(!vct.empty());
            assert_eq!(vct.last_bit_idx(), i - 1);
            assert_eq!(vct.len(), (i - 1) + 1);
            assert_eq!(vct.last_element_byte_idx(), usize::from(i - 1 == 8));
            assert_eq!(vct.pop(), 1);
        }

        assert_eq!(vct.pop(), 1); // remove the last bit
        assert!(vct.empty());
        assert_eq!(vct.last_bit_idx(), 0);
        assert_eq!(vct.len(), 0);
        assert_eq!(vct.last_element_byte_idx(), 0);
        assert_eq!(vct.effective_byte_size(), 0);
        assert_eq!(vct.padding_bits(), 0);
    }


    #[test]
    fn vector_bit_make_from_cstr_test() {
        let bits = &"010010101000101010100001".to_string();
        let vb = VectorBit::from(bits);

        assert_eq!(bits.len(), vb.len());

        let len = vb.len();
        for i in 0..len {
            assert_eq!(vb.access(i), (bits.as_bytes()[i] == b'1') as u8);
        }

        // niente free: Drop di VectorBit chiama dealloc automaticamente
    }



    #[test]
    fn vector_bit_concat_test() {
        let mut a = VectorBit::new();
        let mut b = VectorBit::new();

        // test empty concat
        assert!(a.empty());
        assert!(b.empty());
        a.push_all(b.data().as_ptr(), b.len());
        assert!(a.empty());

        // test concat empty + 65 bit
        for _ in 1..=65 {
            b.push(1);
        }
        a.push_all(b.data().as_ptr(), b.len());
        assert_eq!(b.len(), 65);
        assert_eq!(a.len(), b.len());

        for i in 0..65 {
            assert_eq!(a.access(i), b.access(i));
        }

        assert!(a.equal(&b));
        assert!(a.has_padding_bits());

        // 130 bit
        a.push_all(b.data().as_ptr(), b.len());
        assert_eq!(a.len(), 130);
        assert!(a.has_padding_bits());

        for i in 0..a.len() {
            assert_eq!(a.access(i), 1);
        }

        // clear a and b
        a.clear();
        b.clear();

        let bits = "010010101000101010100001";
        for c in bits.bytes() {
            b.push(if c == b'1' { 1 } else { 0 });
        }

        assert_eq!(b.access(0), 0);
        assert_eq!(b.access(1), 1);
        assert_eq!(b.access(2), 0);
        assert_eq!(b.access(3), 0);
        assert_eq!(b.access(4), 1);
        assert_eq!(b.access(5), 0);

        assert_eq!(b.access(6), 1);
        assert_eq!(b.access(7), 0);
        assert_eq!(b.access(8), 1);
        assert_eq!(b.access(9), 0);
        assert_eq!(b.access(10), 0);
        assert_eq!(b.access(11), 0);

        assert_eq!(b.access(12), 1);
        assert_eq!(b.access(13), 0);
        assert_eq!(b.access(14), 1);
        assert_eq!(b.access(15), 0);
        assert_eq!(b.access(16), 1);
        assert_eq!(b.access(17), 0);
        assert_eq!(b.access(18), 1);

        assert_eq!(b.access(19), 0);
        assert_eq!(b.access(20), 0);
        assert_eq!(b.access(21), 0);
        assert_eq!(b.access(22), 0);
        assert_eq!(b.access(23), 1);

        a.push_all(b.data().as_ptr(), b.len());
        assert!(a.equal(&b));

        // AGAIN
        a.push_all(b.data().as_ptr(), b.len());

        let bits_bits = "010010101000101010100001010010101000101010100001";
        assert_eq!(bits_bits.len(), a.len());
        for i in 0..a.len() {
            assert_eq!((bits_bits.as_bytes()[i] == b'1') as u8, a.access(i));
        }

        // Second block: cat tests
        {
            let a = VectorBit::from(&"010".to_string());
            let b = VectorBit::from(&"000".to_string());
            let c = VectorBit::from(&"100".to_string());
            let d = VectorBit::from(&"111".to_string());
            let e = VectorBit::from(&"001".to_string());

            let mut z = VectorBit::new();

            z.cat(&a);
            assert!(z.equal(&a));

            z.cat(&b);
            assert!(z.equal(&VectorBit::from(&"010000".to_string())));

            z.cat(&c);
            assert!(z.equal(&VectorBit::from(&"010000100".to_string())));

            z.cat(&d);
            assert!(z.equal(&VectorBit::from(&"010000100111".to_string())));

            z.cat(&e);
            assert!(z.equal(&VectorBit::from(&"010000100111001".to_string())));
        }
    }



    #[test]
    fn vector_bit_advanced_compare_test() {
        // ── blocco 1: 1 bit, padding diverso ──
        {
            let mut bit_src = VectorBit::new();
            bit_src.resize(8);

            let mut bit_dst = VectorBit::new();
            bit_dst.resize(8);

            bit_src.push(1);
            bit_dst.push(1);

            let dst_back_byte = bit_dst.back_byte();
            let src_back_byte = bit_src.back_byte();

            assert_eq!(unsafe { bitutils::access_bit(src_back_byte, 0) }, true);

            // simulate a different padding at the end between bit_dst & bit_src
            unsafe {
                bitutils::assign_bit(src_back_byte, 1, 1);
                bitutils::assign_bit(dst_back_byte, 1, 0);
            }

            assert_eq!(bit_src.len(), 1);
            assert_eq!(bit_dst.len(), 1);
            unsafe {
                assert_ne!(*dst_back_byte, *src_back_byte);
            }
            assert!(bit_src.equal(&bit_dst));
        }

        // ── blocco 2: loop 0..128 ──
        {
            for i in 0..128usize {
                let mut bit_src = VectorBit::new();
                let mut bit_dst = VectorBit::new();

                bit_src.resize(i + 1);
                bit_dst.resize(i + 1);

                for _ in 1..=(i + 1) {
                    bit_src.push(1);
                    bit_dst.push(1);
                }

                assert_eq!(bit_src.back(), bit_dst.back());

                let dst_back_byte = bit_dst.back_byte();
                let src_back_byte = bit_src.back_byte();

                assert_eq!(
                    bit_src.last_element_byte_idx(),
                    bit_dst.last_element_byte_idx()
                );
                unsafe {
                    assert_eq!(
                        bitutils::access_bit(src_back_byte, 0),
                        bitutils::access_bit(dst_back_byte, 0)
                    );
                }

                // simulate a different padding at the end
                if (i + 1) % 8 != 0 {
                    unsafe {
                        bitutils::assign_bit(src_back_byte, (i + 1) % 8, 1);
                        bitutils::assign_bit(dst_back_byte, (i + 1) % 8, 0);
                    }
                }

                assert_eq!(bit_src.len(), i + 1);
                assert_eq!(bit_dst.len(), i + 1);

                assert_eq!(bit_src.back(), 1);
                assert_eq!(bit_dst.back(), 1);
                assert_eq!(bit_src.back(), bit_dst.back());

                // the different padding must lead different result on naive comparison
                unsafe {
                    if (i + 1) % 8 != 0 {
                        assert_ne!(*dst_back_byte, *src_back_byte);
                    } else {
                        assert_eq!(*dst_back_byte, *src_back_byte);
                    }
                }

                // canary: se `equal` non ignora il padding, questo ramo
                // viene eseguito e fallisce, segnalando il bug.
                if !bit_src.equal(&bit_dst) {
                    let x = bit_src.equal(&bit_dst);
                    if (i + 1) % 8 != 0 {
                        assert!(x);
                    } else {
                        assert!(!x);
                    }
                }
            }
        }

        // ── blocco 3: "001" con padding diverso ──
        {
            let mut a = VectorBit::from(&"001".to_string());
            let mut b = VectorBit::from(&"001".to_string());
            let a_back = a.back_byte();
            let b_back = b.back_byte();

            unsafe {
                bitutils::assign_bit(a_back, 3, 0);
                bitutils::assign_bit(b_back, 3, 1);
                assert_ne!(*a_back, *b_back);
            }

            assert_eq!(a.back_byte_without_padding(), b.back_byte_without_padding());
            assert!(a.equal(&b));
        }
    }


    #[test]
    fn vector_bit_dup_test() {
        // ── blocco 1: dup di "001" ──
        {
            let src = VectorBit::from(&"001".to_string());
            let cpy = src.dup();

            assert!(src.equal(&cpy));
        }

        // ── blocco 2: dup di 200007 bit alternati ──
        {
            let mut src = VectorBit::new();
            for i in 0..200_007usize {
                let bit = if i & 1 == 0 { 1 } else { 0 };
                src.push(bit);
                assert_eq!(src.back(), bit);
            }

            let cpy = src.dup();
            assert!(src.equal(&cpy));
        }
    }




}
