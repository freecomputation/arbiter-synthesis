//! Standalone Milestone 2 reference. Each decimal CSV row gives the profile
//! ID, active mask, feasibility bitmap, minimum group count and policy count.
#![forbid(unsafe_code)]

// Reconstruct a ledger for every candidate grant. Use counts rather than
// the library's intersections of resource-user masks.
fn masks(mut id: u32) -> (u8, u16) {
    let mut codes = [0; 4];
    let mut active = 0;
    for (i, code) in codes.iter_mut().enumerate() {
        *code = id % 12;
        id /= 12;
        if *code != 0 {
            active |= 1 << i;
        }
    }

    let mut feasible = 0;
    for group in 0u8..16 {
        if group & !active != 0 {
            continue;
        }
        let (mut x, mut p, mut y) = (0, 0, 0);
        for (i, &code) in codes.iter().enumerate() {
            if group & (1 << i) == 0 {
                continue;
            }
            x += code % 2;
            p += (code / 2) % 2;
            // Four virtual units allow every reader. A writer occupies all four.
            y += [0, 1, 4][(code / 4) as usize];
        }
        if x <= 1 && p <= 2 && y <= 4 {
            feasible |= 1 << group;
        }
    }
    (active, feasible)
}

// In a downward-closed family, deleting duplicate memberships converts
// any cover into a partition without adding groups. Enumerate partitions
// once each by choosing the block containing the lowest remaining client.
fn groups(remaining: u8, feasible: u16) -> u32 {
    if remaining == 0 {
        return 0;
    }
    let pivot = 1 << remaining.trailing_zeros();
    let mut best = remaining.count_ones();
    for block in 1u8..16 {
        if block & pivot != 0 && block & !remaining == 0 && feasible & (1 << block) != 0 {
            best = best.min(1 + groups(remaining ^ block, feasible));
        }
    }
    best
}

fn local_policies(active: u8, feasible: u16) -> usize {
    (0..=u8::MAX)
        .filter(|&policy| {
            (0u8..16).filter(|&r| r & !active == 0).all(|request| {
                let mut grant = 0u8;
                for i in 0..4 {
                    let row = 2 * i + ((request >> i) & 1);
                    grant |= ((policy >> row) & 1) << i;
                }
                // A maximal grant has no feasible strict superset inside the request.
                grant & !request == 0
                    && feasible & (1 << grant) != 0
                    && !(0u8..16).any(|larger| {
                        larger != grant
                            && larger & grant == grant
                            && larger & !request == 0
                            && feasible & (1 << larger) != 0
                    })
            })
        })
        .count()
}

fn main() {
    for id in 0..12u32.pow(4) {
        let (active, feasible) = masks(id);
        let k = groups(active, feasible);
        let direct = local_policies(active, feasible);
        assert_eq!(k == 0, active == 0);
        assert_eq!(k <= 1, feasible & (1 << active) != 0);
        // Only disabled clients have unreachable truth-table entries.
        let expected = if k <= 1 {
            1 << (4 - active.count_ones())
        } else {
            0
        };
        assert_eq!(direct, expected, "profile {id}");
        println!("{id},{active},{feasible},{k},{direct}");
    }
}
