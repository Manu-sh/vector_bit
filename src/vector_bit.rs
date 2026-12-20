use crate::bitutils;
use crate::bitutils::bytes_required;
use libc::{c_void, malloc, realloc, free, memcpy, memcmp};

#[cfg(test)]
mod test;
mod traits;

#[derive(Default)]
pub struct VectorBit {
    pub(crate) bit_capacity: usize,
    pub(crate) bit_idx:      usize,
    pub(crate) v: *mut       u8 // std::ptr::null_mut()
}

impl VectorBit {

    const VECTOR_BIT_DEFAULT_BIT_CAPACITY: usize = 8;


    pub fn new() -> Self {
        let mut this = Self::default();

        this.v = unsafe { malloc(bytes_required(<Self>::VECTOR_BIT_DEFAULT_BIT_CAPACITY)) as *mut u8 };
        if this.v.is_null() {
            panic!("out of memory");
        }

        this.bit_capacity = <Self>::VECTOR_BIT_DEFAULT_BIT_CAPACITY.into();
        //println!("new().v -> {:?}", this.v);
        return this
    }

    pub fn with_capacity(capacity: usize) -> Self {
        let mut this = Self::new();
        this.expand_of(capacity);
        return this;
    }

    #[inline(always)] pub fn len(&self)      -> usize { return self.bit_idx      }
    #[inline(always)] pub fn capacity(&self) -> usize { return self.bit_capacity } // capacity in bit
    #[inline(always)] pub fn empty(&self)    -> bool  { return self.bit_idx == 0 }
    #[inline(always)] pub fn clear(&mut self)         { self.bit_idx = 0         }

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
    pub fn shrink_to_fit(&mut self) {

        let new_byte_capacity = bytes_required(self.bit_idx+1);
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, new_byte_capacity) as *mut u8 };

        if nv.is_null() {
            return; // do nothing
        }

        self.bit_capacity = new_byte_capacity * 8;
    }

    #[inline(always)]
    pub fn data(&self) -> &mut [u8] {
        return unsafe { std::slice::from_raw_parts_mut(self.v, self.len()) };
    }

    #[inline(always)]
    pub unsafe fn assign_unsafe(&mut self, bit_index: usize, value: u8) {
        debug_assert!(bit_index < self.capacity());
        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    #[inline(always)]
    pub unsafe fn access_unsafe(&self, bit_index: usize) -> u8 {
        debug_assert!(bit_index < self.capacity());
        unsafe { return bitutils::access_bit(self.v, bit_index) as u8 }
    }


    #[inline(always)]
    pub fn assign(&mut self, bit_index: usize, value: u8) {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    #[inline(always)]
    pub fn access(&self, bit_index: usize) -> u8 {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

        unsafe { return bitutils::access_bit(self.v, bit_index) as u8 }
    }


    #[inline(always)]
    pub fn fast_pop(&mut self) {
        self.bit_idx -= (self.bit_idx > 0) as usize; // same of: bit_idx -= bit_idx > 0 ? 1 : 0
    }

    // the back bit, if self is empty the result is undefined
    #[inline(always)]
    pub fn back(&self) -> u8 {
        return self.access(self.last_bit_idx());
    }

    #[inline]
    pub fn push(&mut self, value: u8) {

        debug_assert!(self.bit_idx <= self.bit_capacity - 1);

        if self.bit_idx == self.bit_capacity-1 { // if (UNLIKELY(self->bit_idx >= self->bit_capacity-1)) {
            debug_assert!(self.bit_capacity != <usize>::MAX);
            self.growth(self.bit_capacity * 2); // doubling the bit capacity
        }

        unsafe { self.assign_unsafe(self.bit_idx, value); }
        self.bit_idx += 1;
    }

    #[inline(always)]
    pub fn pop(&mut self) -> u8 {

        if self.empty() {
            panic!("pop on empty vector_bit is not allowed");
        }

        return unsafe { self.pop_unsafe() };
    }

    /* it doesn't check if vector is empty so you MUST check it calling self.empty() */
    #[inline]
    pub unsafe fn pop_unsafe(&mut self) -> u8 {

        debug_assert!(self.empty() == false);

        self.bit_idx -= 1;
        let ret: u8 = unsafe { self.access_unsafe(self.bit_idx) };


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
        // println!("attempt to free: {:?}", self.v);
        // println!("cap: {}", self.bit_capacity);
        // println!("idx: {}", self.bit_idx);
        unsafe { free(self.v as *mut c_void); }
        // self.v = std::ptr::null_mut();
        // self.bit_capacity = 0;
        // self.bit_idx = 0;
    }

}
