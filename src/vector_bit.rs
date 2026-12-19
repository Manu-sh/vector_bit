use libc::{c_void, malloc, realloc, free, memcpy, memcmp};
use crate::bitutils;
use crate::bitutils::bytes_required;

#[cfg(test)]
mod test;
mod traits;

const VECTOR_BIT_DEFAULT_BIT_CAPACITY: usize = 8;

#[derive(Default)]
pub struct VectorBit {
    pub(crate) bit_capacity: usize,
    pub(crate) bit_idx:      usize,
    pub(crate) v: *mut       u8 // std::ptr::null_mut()
}

impl VectorBit {

    pub fn new() -> Self {
        let mut this = Self::default();

        this.v = unsafe { malloc(bytes_required(VECTOR_BIT_DEFAULT_BIT_CAPACITY)) as *mut u8 };
        if this.v.is_null() {
            panic!("out of memory");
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
    #[inline] pub fn clear(&mut self)         { self.bit_idx = 0         }

    pub fn resize(&mut self, bit_len: usize) {

        let byte_capacity = bytes_required(bit_len);
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, byte_capacity) as *mut u8 };

        if nv.is_null() {
            panic!("out of memory");
        }

        self.v = nv;
        self.bit_capacity = byte_capacity * 8;
        self.bit_idx = if self.bit_idx >= bit_len { bit_len } else { self.bit_idx };
    }


    #[inline]
    pub fn data(&self) -> &mut [u8] {
        return unsafe { std::slice::from_raw_parts_mut(self.v, self.len()) };
    }

    #[inline]
    pub fn assign_fast(&mut self, bit_index: usize, value: u8) {
        assert!(bit_index < self.capacity());
        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    #[inline]
    pub fn access_fast(&self, bit_index: usize) -> u8 {
        assert!(bit_index < self.capacity());
        unsafe { return bitutils::access_bit(self.v, bit_index) as u8 }
    }


    pub fn assign(&mut self, bit_index: usize, value: u8) {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    pub fn access(&self, bit_index: usize) -> u8 {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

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

        self.assign_fast(self.bit_idx, value);
        self.bit_idx += 1;
    }

    /* it doesn't check if vector is empty so you MUST check it calling vector_bit_isempty() */
    pub fn pop(&mut self) -> u8 {

        //assert!(self.empty() == false);

        if self.empty() {
            panic!("pop on empty vector_bit is not allowed");
        }

        self.bit_idx -= 1;
        let ret: u8 = self.access_fast(self.bit_idx);


        /* doubling-halving: growDown */
        if (self.bit_capacity >> 5) > self.bit_idx { // if (UNLIKELY(self->bit_capacity / (4 * 8) > self->bit_idx)) {

            let byte_capacity: usize = bytes_required(self.bit_capacity / 2); // halving the bit capacity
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

    // deep copy
    pub fn dup(&self) -> Self {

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


impl Drop for VectorBit {

    fn drop(&mut self) {
        unsafe { free(self.v as *mut c_void); }
        self.v = std::ptr::null_mut();
        self.bit_capacity = 0;
        self.bit_idx = 0;
    }

}
