//! Four clients and three simultaneous resource constraints. A request
//! and a grant are client masks, with A in bit 0 through D in bit 3.
//! A grant commits the entire bundle in the current round.

pub const CLIENTS: usize = 4;
pub const MASKS: u8 = 1 << CLIENTS;
pub const PROFILES: u16 = 12u16.pow(CLIENTS as u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Access {
    #[default]
    None,
    Read,
    Write,
}

/// A client can require any combination of the three resources.
/// The empty bundle disables the client.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bundle {
    pub exclusive: bool,
    pub slot: bool,
    pub access: Access,
}

impl Bundle {
    pub fn code(self) -> u8 {
        let mode = match self.access {
            Access::None => 0,
            Access::Read => 1,
            Access::Write => 2,
        };
        4 * mode + 2 * u8::from(self.slot) + u8::from(self.exclusive)
    }

    pub fn from_code(code: u8) -> Option<Self> {
        let access = match code / 4 {
            0 => Access::None,
            1 => Access::Read,
            2 => Access::Write,
            _ => return None,
        };
        Some(Self {
            exclusive: code & 1 != 0,
            slot: code & 2 != 0,
            access,
        })
    }
}

/// Every subset of active clients is an admissible request, even when
/// the full request cannot be granted. The masks encode resource users.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    exclusive: u8,
    slots: u8,
    readers: u8,
    writers: u8,
}

impl Profile {
    pub fn new(bundles: [Bundle; CLIENTS]) -> Self {
        let mut p = Self::default();
        for (index, bundle) in bundles.into_iter().enumerate() {
            let bit = 1 << index;
            if bundle.exclusive {
                p.exclusive |= bit;
            }
            if bundle.slot {
                p.slots |= bit;
            }
            match bundle.access {
                Access::None => {}
                Access::Read => p.readers |= bit,
                Access::Write => p.writers |= bit,
            }
        }
        p
    }

    /// Little-endian base 12, one digit per client.
    pub fn from_id(mut id: u16) -> Option<Self> {
        if id >= PROFILES {
            return None;
        }
        let mut bundles = [Bundle::default(); CLIENTS];
        for slot in &mut bundles {
            *slot = Bundle::from_code((id % 12) as u8)?;
            id /= 12;
        }
        Some(Self::new(bundles))
    }

    /// Keep the original bundles for selected clients, disabling all others.
    pub fn restrict(self, mask: u8) -> Self {
        Self {
            exclusive: self.exclusive & mask,
            slots: self.slots & mask,
            readers: self.readers & mask,
            writers: self.writers & mask,
        }
    }

    pub fn active(self) -> u8 {
        self.exclusive | self.slots | self.readers | self.writers
    }

    pub fn admits(self, request: u8) -> bool {
        request & !self.active() == 0
    }

    pub fn feasible(self, grants: u8) -> bool {
        let writes = grants & self.writers;
        self.admits(grants)
            && (grants & self.exclusive).count_ones() <= 1
            && (grants & self.slots).count_ones() <= 2
            && (writes == 0 || (writes.count_ones() == 1 && grants & self.readers == 0))
    }

    /// A client must take when alone. Thus private access is possible
    /// exactly when every client can take at once, by downward closure.
    pub fn direct(self) -> bool {
        self.feasible(self.active())
    }

    /// Count valid private truth tables. Each inactive client has one
    /// unused bit (what to do if it requests), hence two encodings.
    pub fn direct_policies(self) -> u16 {
        if self.direct() {
            1 << (CLIENTS - self.active().count_ones() as usize)
        } else {
            0
        }
    }
}

mod plan;
mod runtime;
mod verify;
pub use plan::{synthesize, Edge, Plan};
pub use runtime::{Change, Error, Runtime, Stats};
pub use verify::{check, Violation};
