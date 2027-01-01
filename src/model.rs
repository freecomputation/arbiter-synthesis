//! Inputs, outputs and the admission contract. Each request lasts one round.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Request {
    Idle = 0,
    A = 1,
    B = 2,
    Both = 3,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Grant {
    None = 0,
    A = 1,
    B = 2,
}

impl Request {
    pub const ALL: [Self; 4] = [Self::Idle, Self::A, Self::B, Self::Both];

    /// A grant goes to a requester, and no nonempty round is wasted.
    /// A double grant is unrepresentable in the mediated interface.
    pub fn permits(self, grant: Grant) -> bool {
        match grant {
            Grant::None => self == Self::Idle,
            Grant::A => matches!(self, Self::A | Self::Both),
            Grant::B => matches!(self, Self::B | Self::Both),
        }
    }
}

/// Set of inputs possible until the next admission change. Disjoint is a
/// trusted guarantee of non-overlap, never inferred from recent observations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Domain {
    SoloA,
    SoloB,
    Disjoint,
    Shared,
}

impl Domain {
    pub fn admits(self, request: Request) -> bool {
        match self {
            Self::SoloA => matches!(request, Request::Idle | Request::A),
            Self::SoloB => matches!(request, Request::Idle | Request::B),
            Self::Disjoint => request != Request::Both,
            Self::Shared => true,
        }
    }
}
