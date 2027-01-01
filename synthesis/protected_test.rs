// The shell runner appends a second test over every generated payload width.
#[path = "generated/protected.rs"]
mod protected;

// Solve one even-parity equation per check row, independently of the
// generated encoder's running XOR of position numbers.
fn reference<const N: usize>(k: usize, payload: u64) -> [u8; N] {
    let n = (k..64).find(|&n| (1u64 << (n - k)) > n as u64).unwrap();
    assert_eq!(N, (n + 7) / 8);
    let mut word = 0u64;
    let mut src = 0;
    for i in 1..=n {
        if !i.is_power_of_two() {
            word |= ((payload >> src) & 1) << (i - 1);
            src += 1;
        }
    }
    assert_eq!(src, k);
    for j in 0..(n - k) {
        let p = 1usize << j;
        let mut mask = 0u64;
        for i in 1..=n {
            if i & p != 0 {
                mask |= 1 << (i - 1);
            }
        }
        if (word & mask).count_ones() % 2 != 0 {
            word |= 1 << (p - 1);
        }
    }
    word.to_le_bytes()[..N].try_into().unwrap()
}

fn check<const N: usize>(
    k: usize,
    encode: fn(u64) -> Option<[u8; N]>,
    decode: fn([u8; N]) -> Option<(u64, u8)>,
) {
    let n = (k..64).find(|&n| (1u64 << (n - k)) > n as u64).unwrap();
    let mask = (1u64 << k) - 1;
    let sample = |x| {
        let frame = encode(x).unwrap();
        assert_eq!(frame, reference::<N>(k, x), "k={k} x={x}");
        assert_eq!(decode(frame), Some((x, 0)));
        for i in 0..8 * N {
            let mut bad = frame;
            bad[i / 8] ^= 1 << (i % 8);
            let expected = (i < n).then_some((x, (i + 1) as u8));
            assert_eq!(decode(bad), expected, "k={k} x={x} bit={i}");
        }
    };
    assert_eq!(encode(mask + 1), None);
    assert_eq!(encode(u64::MAX), None);
    if k <= 10 {
        for x in 0..=mask {
            sample(x);
        }
    } else {
        sample(0);
        sample(mask);
        for i in 0..k {
            sample(1 << i);
            sample(mask ^ (1 << i));
        }
    }
}

#[test]
fn theseus_layout_and_range() {
    check(42, protected::encode, protected::decode);
    for (payload, frame) in [
        (0, [0; 6]),
        (1, [7, 0, 0, 0, 0, 0]),
        (2, [0x19, 0, 0, 0, 0, 0]),
        (1 << 41, [0, 0x80, 0, 0x80, 0, 0x80]),
        ((1 << 42) - 1, [0xff, 0x7f, 0xff, 0x7f, 0xff, 0xff]),
        (0x123456789ab, [0x5e, 0x1a, 0xf1, 0x2c, 0xd1, 0x48]),
    ] {
        assert_eq!(protected::encode(payload), Some(frame));
        assert_eq!(protected::decode(frame), Some((payload, 0)));
    }
}

#[test]
fn dense_payloads_and_every_single_error() {
    for i in 0..4096u64 {
        let payload = i.wrapping_mul(0x2ad9db03bc1) & ((1 << 42) - 1);
        let frame = protected::encode(payload).unwrap();
        assert_eq!(frame, reference::<6>(42, payload));
        assert_eq!(protected::decode(frame), Some((payload, 0)));
        for pos in 1..=48 {
            let mut bad = frame;
            bad[(pos - 1) / 8] ^= 1 << ((pos - 1) % 8);
            assert_eq!(protected::decode(bad), Some((payload, pos as u8)));
        }
    }
}

#[test]
fn two_errors_document_the_boundary() {
    let original = 0x123456789ab;
    let clean = protected::encode(original).unwrap();
    let mut rejected = 0;
    let mut aliased = 0;
    let mut seen = [false; 64];
    for a in 1usize..=48 {
        for b in a + 1..=48 {
            let mut frame = clean;
            for pos in [a, b] {
                frame[(pos - 1) / 8] ^= 1 << ((pos - 1) % 8);
            }
            let s = a ^ b;
            seen[s] = true;
            if s > 48 {
                assert_eq!(protected::decode(frame), None);
                rejected += 1;
            } else {
                let (x, reported) = protected::decode(frame).unwrap();
                assert_eq!(reported as usize, s);
                assert_ne!(x, original);
                frame[(s - 1) / 8] ^= 1 << ((s - 1) % 8);
                assert_eq!(reference::<6>(42, x), frame);
                aliased += 1;
            }
        }
    }
    assert!(seen[1..].iter().all(|&v| v));
    assert_eq!((rejected, aliased), (255, 873));
}
