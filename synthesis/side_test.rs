#[path = "generated/side.rs"]
mod side;

// The check rows include position 48 as the external phase. Only the
// resulting total parity, not that phase, occupies transmitted bit 48.
fn reference(rank: u64, odd: bool) -> [u8; 6] {
    let mut word = (odd as u64) << 47;
    let mut src = 0;
    for p in 1usize..48 {
        if !p.is_power_of_two() {
            word |= ((rank >> src) & 1) << (p - 1);
            src += 1;
        }
    }
    assert_eq!(src, 41);
    for check in [1, 2, 4, 8, 16, 32] {
        let mut mask = 0u64;
        for p in 1usize..=48 {
            if p & check != 0 {
                mask |= 1 << (p - 1);
            }
        }
        word |= u64::from((word & mask).count_ones() % 2) << (check - 1);
    }
    let parity = word.count_ones() % 2;
    word = (word & ((1 << 47) - 1)) | (u64::from(parity) << 47);
    word.to_le_bytes()[..6].try_into().unwrap()
}

fn damage(mut frame: [u8; 6], hint: bool, p: usize) -> ([u8; 6], bool) {
    if p == 49 {
        (frame, !hint)
    } else {
        frame[(p - 1) / 8] ^= 1 << ((p - 1) % 8);
        (frame, hint)
    }
}

#[test]
fn layout_and_domain() {
    assert_eq!(side::encode(0, false), Some([0; 6]));
    assert_eq!(side::encode(0, true), Some([0, 128, 0, 128, 0, 128]));
    assert_eq!(side::encode(1, false), Some([7, 0, 0, 0, 0, 128]));
    assert_eq!(side::encode(1, true), Some([7, 128, 0, 128, 0, 0]));
    for odd in [false, true] {
        for invalid in [1u64 << 41, 1u64 << 42, u64::MAX] {
            assert_eq!(side::encode(invalid, odd), None);
        }
        let mask = (1u64 << 41) - 1;
        for i in 0..41 {
            for rank in [1 << i, mask ^ (1 << i), mask] {
                let frame = side::encode(rank, odd).unwrap();
                assert_eq!(frame, reference(rank, odd));
                assert_eq!(side::decode(frame, odd), Some((rank, odd, 0)));
            }
        }
    }
}

#[test]
fn every_single_and_double_fault() {
    for i in 0..128u64 {
        let rank = i.wrapping_mul(0x16d8af41713) & ((1 << 41) - 1);
        for odd in [false, true] {
            let frame = side::encode(rank, odd).unwrap();
            assert_eq!(frame, reference(rank, odd));
            assert_eq!(side::decode(frame, odd), Some((rank, odd, 0)));
            let (mut pair, mut mixed) = (0, 0);
            for a in 1..=49 {
                let (single, hint) = damage(frame, odd, a);
                let expected = Some((rank, odd, a as u8));
                assert_eq!(side::decode(single, hint), expected, "{rank} {odd} {a}");
                for b in a + 1..=49 {
                    let (double, hint2) = damage(single, hint, b);
                    assert_eq!(side::decode(double, hint2), None, "{rank} {odd} {a} {b}");
                    if b == 49 {
                        mixed += 1;
                    } else {
                        pair += 1;
                    }
                }
            }
            assert_eq!((pair, mixed), (1128, 48));
        }
    }
}

#[test]
fn three_faults_can_mimic_bad_hint() {
    // With a clean zero frame, flip check bits 16, 32 and overall parity.
    // The received word now agrees with rank zero, odd phase, bad hint.
    let received = [0, 128, 0, 128, 0, 128];
    assert_eq!(side::decode(received, false), Some((0, true, 49)));
}
