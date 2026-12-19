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
