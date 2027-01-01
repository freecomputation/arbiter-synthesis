#[path = "generated/split.rs"]
mod split;

use split::{decode6, decode7, encode6, encode7};

fn flip<const N: usize>(mut frame: [u8; N], p: usize) -> [u8; N] {
    frame[(p - 1) / 8] ^= 1 << ((p - 1) % 8);
    frame
}

#[test]
fn layout_and_domain() {
    assert_eq!(encode6(0, false), Some([0; 6]));
    assert_eq!(encode7(0, true), Some([0, 128, 0, 128, 0, 128, 1]));
    for odd in [false, true] {
        for invalid in [1u64 << 41, 1u64 << 42, u64::MAX] {
            assert_eq!(encode6(invalid, odd), None);
            assert_eq!(encode7(invalid, odd), None);
        }
        for rank in [0, 1, 1 << 40, (1 << 41) - 1] {
            let short = encode6(rank, odd).unwrap();
            let long = encode7(rank, odd).unwrap();
            assert_eq!(short[..], long[..6]);
            assert_eq!(long[6], odd as u8);
            for hint in [false, true] {
                let expected = Some((rank, odd, ((hint != odd) as u8) << 7));
                assert_eq!(decode6(short, hint), expected);
                assert_eq!(decode7(long, hint), expected);
                for padding in 1..=127 {
                    let mut bad = long;
                    bad[6] |= padding << 1;
                    assert_eq!(decode7(bad, hint), None);
                }
            }
        }
    }
}

// The six-byte projection omits column 48. Label overall parity with zero.
// A double at columns i and j looks like a single at i XOR j XOR 48
// exactly when that third column occurs. Its correction changes the phase.
fn check_double(frame: [u8; 6], odd: bool, hint: bool, a: usize, b: usize) -> bool {
    let third = a % 48 ^ b % 48 ^ 48;
    if third >= 48 {
        assert_eq!(decode6(frame, hint), None);
        return false;
    }
    let pos = if third == 0 { 48 } else { third };
    let (rank, recovered, status) = decode6(frame, hint).unwrap();
    assert_eq!(recovered, !odd);
    assert_eq!(status, pos as u8 | if hint == odd { 128 } else { 0 });
    assert_eq!(encode6(rank, recovered), Some(flip(frame, pos)));
    true
}

#[test]
fn both_estimates_with_all_single_and_double_masks() {
    for i in 0..128u64 {
        let rank = i.wrapping_mul(0x16d8af41713) & ((1 << 41) - 1);
        for odd in [false, true] {
            let short = encode6(rank, odd).unwrap();
            let long = encode7(rank, odd).unwrap();
            for hint in [false, true] {
                let flag = if hint == odd { 0 } else { 128 };
                let clean = Some((rank, odd, flag));
                assert_eq!(decode6(short, hint), clean);
                assert_eq!(decode7(long, hint), clean);
                let (mut alias, mut rejected, mut guarded) = (0, 0, 0);
                for a in 1..=49 {
                    let expected = Some((rank, odd, flag | a as u8));
                    assert_eq!(decode7(flip(long, a), hint), expected);
                    if a <= 48 {
                        assert_eq!(decode6(flip(short, a), hint), expected);
                    }
                    for b in a + 1..=49 {
                        assert_eq!(decode7(flip(flip(long, a), b), hint), None);
                        guarded += 1;
                        if b <= 48 {
                            let bad = flip(flip(short, a), b);
                            if check_double(bad, odd, hint, a, b) {
                                alias += 1;
                            } else {
                                rejected += 1;
                            }
                        }
                    }
                }
                assert_eq!((alias, rejected, guarded), (768, 360, 1176));
            }
        }
    }
}

#[test]
fn opposite_phases_can_produce_the_same_received_six_bytes() {
    let odd = encode6(0, true).unwrap();
    let even = encode6(0, false).unwrap();
    let received = flip(flip(odd, 16), 32);
    assert_eq!(received, flip(even, 48));
    assert_eq!(decode6(received, true), Some((0, false, 176)));
    assert_eq!(decode6(received, false), Some((0, false, 48)));
    let long = encode7(0, true).unwrap();
    for hint in [false, true] {
        assert_eq!(decode7(flip(flip(long, 16), 32), hint), None);
    }
}
