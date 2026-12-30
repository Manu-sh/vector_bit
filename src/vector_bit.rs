use crate::bitutils;
use crate::bitutils::bytes_required;
use libc::{c_void, malloc, realloc, free};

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

    pub const VECTOR_BIT_DEFAULT_BIT_CAPACITY: usize = 8;

    /// a new VectorBit with [`Self::VECTOR_BIT_DEFAULT_BIT_CAPACITY`]
    ///
    /// # Panics
    /// Panics when out of memory
    ///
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

    /// a new VectorBit with specified `capacity` in bit
    ///
    /// # Panics
    /// Panics when out of memory
    ///
    /// # Arguments
    ///
    /// * `capacity` - capacity in bit if capacity is less than [`Self::VECTOR_BIT_DEFAULT_BIT_CAPACITY`] the user request will be silently ignored and
    /// the value of [`Self::VECTOR_BIT_DEFAULT_BIT_CAPACITY`] is used instead
    ///
    pub fn with_capacity(capacity: usize) -> Self {
        let mut this = Self::new();
        this.growth(capacity);
        return this;
    }

    /// how many bits are stored
    #[inline(always)] pub fn len(&self)      -> usize { return self.bit_idx      }

    /// capacity in bits
    #[inline(always)] pub fn capacity(&self) -> usize { return self.bit_capacity } // capacity in bit

    /// return true when empty
    #[inline(always)] pub fn empty(&self)    -> bool  { return self.bit_idx == 0 }

    /// clear the VectorBit without any kind of realloc/free/etc
    #[inline(always)] pub fn clear(&mut self)         { self.bit_idx = 0         }

    /// resize the VectorBit
    ///
    /// `bit_len < self.capacity()` -> shrink to `capacity=byte_required(bit_len)` and change `len()` to `bit_len`
    ///
    /// `bit_len > self.capacity()` -> grow to `capacity=byte_required(bit_len)` `len()` is leaved untouched
    ///
    /// # Panics
    /// Panics when out of memory
    ///
    /// # Arguments
    ///
    /// * `bit_len` - desidered capacity in bit the closest amount of bytes to store `bit_len` bits will be used
    ///  when `bit_len` is 0 -> 1 byte is used instead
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

    /// the cpp shrink_to_fit() - this function is used to reduce the capacity of a VectorBit to match its length(), effectively freeing any unused memory.
    ///
    /// if the internal realloc() fails the VectorBit is leaved untouched
    #[inline]
    pub fn shrink_to_fit(&mut self) {

        let new_byte_capacity = bytes_required(self.bit_idx+1); // TODO: tecnicamente gli integer overflow non sono gestiti
        let nv: *mut u8 = unsafe { realloc(self.v as *mut c_void, new_byte_capacity) as *mut u8 };

        if nv.is_null() {
            return; // do nothing
        }

        self.bit_capacity = new_byte_capacity * 8;
    }


    /// return the internal buffer as rust mutable array
    ///
    /// # Safety
    /// if you mutate the VectorBit in any way after calling `data()` the value returned before by `data()` itself is not valid anymore
    /// # Examples
    ///
    /// ```ignore
    /// let x = vbit.data();
    /// vbit.push(1); // after mutating vbit using x is now UB
    /// f(x)          // UB: Undefined Behavior
    /// ```
    ///
    /// # Panics
    /// see [`std::slice::from_raw_parts_mut`]
    ///
    #[inline(always)]
    pub unsafe fn data(&self) -> &mut [u8] {
        return unsafe { std::slice::from_raw_parts_mut(self.v, self.byte_capacity()) };
    }

    /// update a bit into VectorBit
    /// this is the fastest method to update a single bit into a VectorBit
    ///
    /// # Safety
    /// if called with `bit_index` `>=` `capacity()` then is UB.
    ///
    /// note: `vbit.assign_unsafe(vbit.capacity() - 1, 1)` is a legit use case,
    /// but you probably want to use `vbit.assign_unsafe(vbit.len() - 1, 1)`,
    /// because this function gives you access to the internal buffer of VectorBit
    /// and doesn't update `len()` or any other internal state in any way.
    ///
    /// # Examples
    /// ```ignore
    /// // a valid use case
    /// let mut vbit = VectorBit::with_capacity(12); // this will result in 16 bits of capacity not 12
    /// let len = vbit.len();                 // 0
    /// let cap = vbit.capacity();            // 16
    /// unsafe { vbit.assign_unsafe(15, 1) }; // safe because the effective bit capacity is 16
    /// ```
    ///
    /// ```ignore
    /// // another valid use case
    /// let mut vbit = VectorBit::with_capacity(0); // this will result 8 or more bits
    /// let len = vbit.len();                       // 0
    /// let cap = vbit.capacity();                  // 8 or more bits
    /// unsafe { vbit.assign_unsafe(7, 1) };        // safe because the effective bit capacity is 8
    /// ```
    ///
    /// ```ignore
    /// // invalid use case
    /// let mut vbit = VectorBit::new();
    /// unsafe { vbit.assign_unsafe(vbit.capacity(), 1) }; // UB should be vbit.capacity()-1 instead
    /// ```
    ///
    #[inline(always)]
    pub unsafe fn assign_unsafe(&mut self, bit_index: usize, value: u8) {
        debug_assert!(bit_index < self.capacity());
        unsafe { bitutils::assign_bit(self.v, bit_index, value) }
    }

    /// access a bit into VectorBit this is the fastest method to access a bit of VectorBit
    ///
    /// # Safety
    /// if called with `bit_index` `>=` `capacity()` then is UB,
    /// you probably want to use this with `bit_index <= self.len() - 1`
    /// see [`Self::assign_unsafe()`] for more details
    ///
    #[inline(always)]
    pub unsafe fn access_unsafe(&self, bit_index: usize) -> u8 {
        debug_assert!(bit_index < self.capacity());
        unsafe { return bitutils::access_bit(self.v, bit_index) as u8 }
    }

    /// change a bit into VectorBit
    ///
    /// # Panics
    /// when bit_index >= len()
    #[inline(always)]
    pub fn assign(&mut self, bit_index: usize, value: u8) {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

        unsafe { self.assign_unsafe(bit_index, value) };
    }

    /// access a bit into VectorBit
    ///
    /// # Panics
    /// when bit_index >= len()
    #[inline(always)]
    pub fn access(&self, bit_index: usize) -> u8 {

        if bit_index >= self.len() {
            panic!("index out of bound");
        }

        return unsafe { self.access_unsafe(bit_index) };
    }


    /// the fastest way to pop an element from VectorBit, realloc() is not triggered
    #[inline(always)]
    pub fn fast_pop(&mut self) {
        self.bit_idx -= (self.bit_idx > 0) as usize; // same of: bit_idx -= bit_idx > 0 ? 1 : 0
    }

    /// the back bit
    ///
    /// # Safety
    ///
    /// if VectorBit is empty() and you are calling this function will not result in UB
    /// but the return value is unspecified (garbage bits)
    ///
    #[inline(always)]
    pub unsafe fn back_unsafe(&self) -> u8 {
        return unsafe { self.access_unsafe(self.last_bit_idx()) };
    }

    /// the back bit
    ///
    /// # Panics
    ///
    /// when VectorBit is empty()
    ///
    #[inline(always)]
    pub fn back(&self) -> u8 {
        return self.access(self.last_bit_idx());
    }


    /// push a bit into VectorBit, realloc() may occur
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

    /// pop() a bit, realloc() may occur
    ///
    /// # Panics
    /// if called on empty() VectorBit
    ///
    #[inline(always)]
    pub fn pop(&mut self) -> u8 {

        if self.empty() {
            panic!("pop on empty vector_bit is not allowed");
        }

        return unsafe { self.pop_unsafe() };
    }

    /* it doesn't check if vector is empty so you MUST check it calling self.empty() */
    /// pop() a bit, realloc() may occur
    ///
    /// # Safety
    /// you must be sure the VectorBit is not empty() before calling this function
    ///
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
                return ret; // do nothing
            }

            self.v = nv;
            self.bit_capacity = byte_capacity * 8;
        }

        return ret;
    }



}


impl Drop for VectorBit {

    #[inline]
    fn drop(&mut self) {
        unsafe { free(self.v as *mut c_void); }
    }

}
