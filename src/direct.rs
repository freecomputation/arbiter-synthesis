//! Exhaust the two local Boolean functions. Neither gets the other input.
use crate::model::{Domain, Grant, Request};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy(u8);

impl Policy {
    pub fn all() -> impl Iterator<Item = Self> {
        (0..16).map(Self)
    }

    pub fn id(self) -> u8 {
        self.0
    }

    /// The two bits of a local table encode "take" when idle and requesting.
    fn take(local: u8, request: bool) -> bool {
        local & (1 << u8::from(request)) != 0
    }

    /// None indicates two simultaneous grants. The observer can report a
    /// collision, but cannot resolve one on the clients' behalf.
    pub fn output(self, input: Request) -> Option<Grant> {
        let a = Self::take(self.0 & 3, matches!(input, Request::A | Request::Both));
        let b = Self::take(self.0 >> 2, matches!(input, Request::B | Request::Both));
        match (a, b) {
            (false, false) => Some(Grant::None),
            (true, false) => Some(Grant::A),
            (false, true) => Some(Grant::B),
            (true, true) => None,
        }
    }

    /// A local strategy already fails on one input if overlap is possible.
    pub fn counterexample(self, domain: Domain) -> Option<Request> {
        Request::ALL
            .into_iter()
            .find(|&r| domain.admits(r) && !self.output(r).is_some_and(|g| r.permits(g)))
    }
}

pub fn find(domain: Domain) -> Option<Policy> {
    Policy::all().find(|p| p.counterexample(domain).is_none())
}
