//! Standalone reference for Milestone 1. Uses a complete set of distinguishing
//! traces for one or two states. Depends only on the Rust standard library.
#![forbid(unsafe_code)]

const BOTH: usize = 3;

// Request and grant masks use A = 1, B = 2. A double grant is always illegal.
fn legal(request: usize, grant: usize) -> bool {
    matches!((request, grant), (0, 0) | (1, 1) | (2, 2) | (3, 1 | 2))
}

fn direct(overlap: bool) -> Vec<usize> {
    let max_request = if overlap { BOTH } else { 2 };
    (0..16)
        .filter(|&policy| {
            (0..=max_request).all(|request| {
                // The low two bits are A's truth table and the high two B's.
                let a = (policy >> (request & 1)) & 1;
                let b = (policy >> (2 + (request >> 1))) & 1;
                legal(request, a | (b << 1))
            })
        })
        .collect()
}

fn passes(rows: &[usize], trace: &[usize]) -> bool {
    let mut state = 0;
    let mut last_winner = 0;
    for &request in trace {
        let digit = rows[4 * state + request];
        let grant = digit % 3;
        state = digit / 3;
        if !legal(request, grant) {
            return false;
        }
        if request == BOTH {
            if grant == last_winner {
                return false;
            }
            last_winner = grant;
        }
    }
    true
}

// Three ties require distinct first and second states with opposite winners.
// The third tie forces the transition back to state zero. With at most two
// states, every tie therefore toggles the state. Insert each non-tie after
// one and two ties. Each insertion must grant correctly and preserve state,
// or the following tie repeats a winner. These checks cover every row and
// imply alternation by induction, even across arbitrarily long gaps.
fn accepts(rows: &[usize]) -> bool {
    passes(rows, &[BOTH, BOTH, BOTH])
        && (0..BOTH).all(|x| passes(rows, &[BOTH, x, BOTH]) && passes(rows, &[BOTH, BOTH, x, BOTH]))
}

fn main() {
    for overlap in [false, true] {
        let ids = direct(overlap);
        println!("direct overlap={overlap} tested=16 valid={ids:?}");
        assert_eq!(ids.len(), usize::from(!overlap));
    }

    for states in [1_usize, 2] {
        let radix = 3 * states;
        let mut rows = vec![0; 4 * states];
        let total = radix.pow(rows.len() as u32);
        let mut ids = Vec::new();
        for id in 0..total {
            let mut value = id;
            for row in &mut rows {
                *row = value % radix;
                value /= radix;
            }
            if accepts(&rows) {
                ids.push(id);
            }
        }
        println!("controller states={states} tested={total} valid={ids:?}");
        assert_eq!(ids.len(), if states == 1 { 0 } else { 2 });
    }
}
