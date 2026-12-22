use crate::vector_bit::VectorBit;
use crate::bitutils;
use crate::bitutils::take_few_bits;
use crate::bitutils::bytes_required;

use libc::malloc;
use libc::{c_void, realloc, memcpy, memcmp};


#[allow(dead_code)]
impl VectorBit {

    // vector_bit_effective_byte_size
    // how many bytes you effectively need to store the amount of bits that vector_bit actually contains
    // 0 if no bits are stored
    #[inline(always)]
    pub(crate) fn effective_byte_size(&self) -> usize {
        let len = self.len();
        return if len == 0 { 0 } else { bytes_required(len) };
    }

    // FUNCTION TO DEAL WITH UNDERLING MEMORY
    #[inline(always)]
    pub(crate) fn has_padding_bits(&self) -> bool {
        return self.bit_idx & 7 != 0;
    }

    #[inline(always)]
    pub(crate) fn byte_capacity(&self) -> usize {
        return bytes_required(self.bit_capacity);
    }

    #[inline(always)]
    pub(crate) fn last_bit_idx(&self) -> usize {
        return self.bit_idx - (self.bit_idx != 0) as usize // same of: m_bit_idx == 0 ? m_bit_idx : m_bit_idx-1
    }

    #[inline(always)]
    pub(crate) fn last_element_byte_idx(&self) -> usize {

        // self->bit_idx point to the next unused bit
        // if we have 8 bit stored his value is 8 but the last element is stored into this[7]

        let tmp: usize = self.effective_byte_size();
        return tmp - (tmp != 0) as usize; // same of: effective_byte_size() == 0 ? 0 : effective_byte_size() - 1;
    }

    #[inline(always)]
    pub(crate) fn vector_bit_back(&self) -> u8 {
        debug_assert!(self.empty() == false);
        return self.access( self.last_bit_idx() );
    }


    // how many padding bits you have, es. i have 5 bit into self and i have 3 bit of padding (obv you cannot allocate a single bit you have to allocate a byte)
    #[inline(always)]
    pub(crate) fn padding_bits(&self) -> u8 {
        return if self.has_padding_bits() { 8 - (self.bit_idx & 7) as u8 } else { 0 }
    }

    // never null, return the back byte including padding bits or a block with meaningless bits
    // es. you have 14 bit stored into a v of 256 bit capacity, this function return &v[1]
    // these function are useful when you have to deal with memory to make copy with memcpy etc.
    #[inline(always)]
    pub(crate) fn back_byte(&self) -> *mut u8 {
        // with len() == 0 may lead unitialized data but the capacity is always at least 8 bit if the object is in a valid state so is not a buffer-overread
        debug_assert!(self.len() > 0);
        return unsafe { self.v.add(self.last_element_byte_idx()) };
    }

    // cut away the padding bits from the last byte & return the last byte
    #[inline(always)]
    pub(crate) fn back_byte_without_padding(&self) -> u8 {
        let back_byte_with_padding_bits: u8 = unsafe { *self.back_byte() };
        return if self.has_padding_bits() { take_few_bits(back_byte_with_padding_bits, 8-self.padding_bits()) } else { back_byte_with_padding_bits }; // x&7 -> bit_length()%8
    }

    #[inline(always)]
    pub(crate) fn expand_of(&mut self, nbits: usize) {

        // self->bit_idx <= self->bit_capacity-1
        let new_sz_bits = self.len() + nbits + 1;
        self.growth(new_sz_bits);
    }

    #[inline(always)]
    pub(crate) fn cat(&mut self, src: &Self) -> &mut Self {
        self.push_all(src.v, src.len());
        return self;
    }

    // src must not be self->src
    pub(crate) fn push_all(&mut self, src: *const u8, bit_length: usize) { unsafe {

        if bit_length == 0 {
            return;
        }

        // we are lucky 'cause we can block-copy
        if self.has_padding_bits() == false { // if (this->bit_length() % 8 == 0)

            // if bit_length is not a multiple of 8, it's not a problem because the minimum addressable unit is 1 byte.
            // or more, so we can be sure that if bit_length were 9, there would be 2 bytes and not 1 byte.

            let old_sz_bytes = self.effective_byte_size();
            self.expand_of(bit_length);

            //debug_assert!(src != self.v);  // non dovrebbe mai succedere, eventualmente se &o == this usare memmove()
            if src == self.v {
                panic!("attempt to cpy overlapping memory with memcpy");
            }

            let dst: *const u8 = self.v.add(old_sz_bytes);

            #[cfg(debug_assertions)]
            {
                let end: *const u8 = self.v.add(self.capacity());
                debug_assert!(dst.add(bytes_required(bit_length)) <= end); // this mean the next memcpy is safe
            }

            memcpy(
                dst as *mut c_void,
                src as *const c_void,
                bytes_required(bit_length),
            );


            self.bit_idx += bit_length; // due the +1 bit i can do this

            debug_assert!(self.bit_idx <= self.bit_capacity-1);
            return;
        }

        let mut i: usize = 0;
        while i < bit_length {
            let bit_value = bitutils::access_bit(src, i) as u8;
            self.push(bit_value);
            i += 1;
        }

    }}

    // enlarge the vector capacity if needed
    #[inline]
    pub(crate) fn growth(&mut self, bit_len: usize) {

        if self.bit_capacity-1 > bit_len {
            return;
        }

        let byte_capacity: usize = bytes_required(bit_len);
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, byte_capacity) as *mut u8 };

        if nv.is_null() {
            panic!("out of memory");
        }

        self.v = nv;
        self.bit_capacity = byte_capacity * 8;
    }

    #[inline]
    pub(crate) fn to_s(&self) -> String {

        let blen = self.len();
        let mut buf: Vec<u8> = Vec::with_capacity(blen);
        let mut i: usize = 0;
        while i < blen {
            buf.push(b'0' + unsafe { self.access_unsafe(i) as u8 });
            i += 1;
        }

        return unsafe { String::from_utf8_unchecked(buf) };
    }


    pub(crate) fn equal(&self, other: &Self) -> bool {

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

    // deep copy
    pub(crate) fn dup(&self) -> Self {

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
