//! Deterministic Mealy machines over four possible request masks.
//! The search builds table entries, never selects a prewritten arbiter.
use crate::model::{Grant, Request};
use crate::verify;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Width {
    One = 1,
    Two = 2,
}

impl Width {
    pub const ALL: [Self; 2] = [Self::One, Self::Two];

    pub fn states(self) -> usize {
        self as usize
    }

    fn radix(self) -> u32 {
        3 * self as u32
    }

    pub fn count(self) -> u32 {
        self.radix().pow(4 * self as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub grant: Grant,
    pub next: u8,
}

const OUTPUTS: [Grant; 3] = [Grant::None, Grant::A, Grant::B];

/// Entry 4*s + r describes request r in state s. Initial state is zero.
#[derive(Debug, PartialEq, Eq)]
pub struct Table {
    width: Width,
    rows: [Edge; 8],
}

impl Table {
    fn empty(width: Width) -> Self {
        Self {
            width,
            rows: [Edge {
                grant: Grant::None,
                next: 0,
            }; 8],
        }
    }

    pub fn width(&self) -> Width {
        self.width
    }

    pub fn edge(&self, state: u8, request: Request) -> Option<Edge> {
        if state >= self.width as u8 {
            return None;
        }
        Some(self.rows[4 * state as usize + request as usize])
    }

    /// Decode even unsafe policies for the independent, unpruned census.
    /// Every output and next-state digit is in range by construction.
    pub fn from_id(width: Width, mut id: u32) -> Option<Self> {
        let mut table = Self::empty(width);
        for row in &mut table.rows[..4 * width.states()] {
            let digit = id % width.radix();
            *row = Edge {
                grant: OUTPUTS[(digit % 3) as usize],
                next: (digit / 3) as u8,
            };
            id /= width.radix();
        }
        (id == 0).then_some(table)
    }

    pub fn id(&self) -> u32 {
        self.rows[..4 * self.width.states()]
            .iter()
            .rev()
            .fold(0, |id, row| {
                id * self.width.radix() + 3 * u32::from(row.next) + row.grant as u32
            })
    }
}

/// Try smaller state counts first, then increasing IDs within each width.
/// Pruning illegal outputs on *all* rows is sound for existence: a valid
/// controller's unreachable rows can always be filled with legal outputs.
pub fn synthesize() -> Option<Table> {
    for width in Width::ALL {
        let mut candidate = Table::empty(width);
        if fill(&mut candidate, 4 * width.states()) {
            return Some(candidate);
        }
    }
    None
}

// Assign most significant digits first. Depth is at most eight.
fn fill(table: &mut Table, remaining: usize) -> bool {
    if remaining == 0 {
        return verify::check(table).is_ok();
    }
    let i = remaining - 1;
    let request = Request::ALL[i % 4];
    for next in 0..table.width as u8 {
        for grant in OUTPUTS {
            if request.permits(grant) {
                table.rows[i] = Edge { grant, next };
                if fill(table, i) {
                    return true;
                }
            }
        }
    }
    false
}
