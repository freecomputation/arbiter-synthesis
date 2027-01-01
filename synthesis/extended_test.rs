#[path = "generated/extended.rs"]
mod extended;
#[path = "generated/phase.rs"]
mod phase;

// Independent masks for even parity in each equation, then overall parity.
fn reference<const N: usize>(k: usize, payload: u64) -> [u8; N] {
    let n = k + 7;
    let mut word = 0u64;
    let mut j = 0;
    for p in 1..n {
        if !p.is_power_of_two() {
            word |= ((payload >> j) & 1) << (p - 1);
            j += 1;
        }
    }
    assert_eq!(j, k);
    for check in [1, 2, 4, 8, 16, 32] {
        let mut mask = 0u64;
        for p in 1..n {
            if p & check != 0 {
                mask |= 1 << (p - 1);
            }
        }
        word |= u64::from((word & mask).count_ones() % 2) << (check - 1);
    }
    word |= u64::from(word.count_ones() % 2) << (n - 1);
    word.to_le_bytes()[..N].try_into().unwrap()
}

fn test_code<const N: usize>(
    k: usize,
    encode: fn(u64) -> Option<[u8; N]>,
    decode: fn([u8; N]) -> Option<(u64, u8)>,
) {
    let n = k + 7;
    let mask = (1u64 << k) - 1;
    assert_eq!(encode(mask + 1), None);
    assert_eq!(encode(u64::MAX), None);
    // Multiplication by an odd number permutes residues modulo 2^k.
    let mut words = [0u64; 256];
    for (i, item) in words.iter_mut().enumerate() {
        *item = (i as u64).wrapping_mul(0x2ad9db03bc1) & mask;
    }
    for payload in words {
        let clean = encode(payload).unwrap();
        assert_eq!(clean, reference::<N>(k, payload));
        assert_eq!(decode(clean), Some((payload, 0)));
        let mut doubles = 0;
        for a in 0..8 * N {
            let mut single = clean;
            single[a / 8] ^= 1 << (a % 8);
            let expected = (a < n).then_some((payload, (a + 1) as u8));
            assert_eq!(decode(single), expected, "k={k} x={payload} a={a}");
            for b in a + 1..8 * N {
                let mut double = single;
                double[b / 8] ^= 1 << (b % 8);
                assert_eq!(decode(double), None, "k={k} x={payload} a={a} b={b}");
                if b < n {
                    doubles += 1;
                }
            }
        }
        assert_eq!(doubles, n * (n - 1) / 2);
    }
    for i in 0..k {
        for payload in [1 << i, mask ^ (1 << i), mask] {
            let clean = encode(payload).unwrap();
            assert_eq!(clean, reference::<N>(k, payload));
            assert_eq!(decode(clean), Some((payload, 0)));
        }
    }
    // Flipping 1,2,3 leaves the body syndrome zero and masquerades as
    // a single overall-parity fault. This is outside the two-error contract.
    let mut triple = encode(0).unwrap();
    triple[0] ^= 7;
    assert_eq!(decode(triple), Some((1, n as u8)));
}

#[test]
fn phase_41_bits() {
    assert_eq!(phase::encode(1), Some([7, 0, 0, 0, 0, 0x80]));
    assert_eq!(phase::encode((1 << 41) - 1), Some([0xff; 6]));
    test_code(41, phase::encode, phase::decode);
}

#[test]
fn extended_42_bits() {
    assert_eq!(extended::encode(1), Some([7, 0, 0, 0, 0, 0, 1]));
    assert_eq!(
        extended::encode(1 << 41),
        Some([0, 0x80, 0, 0x80, 0, 0x80, 1])
    );
    for tail in 2..=255 {
        assert_eq!(extended::decode([0, 0, 0, 0, 0, 0, tail]), None);
    }
    test_code(42, extended::encode, extended::decode);
}
