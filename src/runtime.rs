//! Admission changes take effect between atomic rounds. An idle round never
//! changes the set of possible future requests.
use crate::{
    direct::{self, Policy},
    model::{Domain, Grant, Request},
    synthesis::{self, Table},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Unchanged,
    Direct,
    Deployed,
    Retired,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    OutsideDomain,
    RequiresArbitration,
    NoController,
    CounterLimit,
}

/// Historical measurements only. Grant selection cannot read these values.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Stats {
    pub rounds: u64,
    pub grants_a: u64,
    pub grants_b: u64,
    pub deployments: u64,
    pub retirements: u64,
    pub arbiter_calls: u64,
}

struct Arbiter {
    table: Table,
    state: u8,
}

impl Arbiter {
    fn grant(&mut self, request: Request, calls: &mut u64) -> Grant {
        *calls += 1;
        let edge = self
            .table
            .edge(self.state, request)
            .expect("verified state");
        self.state = edge.next;
        edge.grant
    }
}

// Replacing this value drops the sole table and its private state. No
// controller, callback, or last-winner cache is retained by the direct path.
enum Path {
    Direct(Policy),
    Mediated(Arbiter),
}

pub struct Runtime {
    domain: Domain,
    path: Path,
    stats: Stats,
}

impl Default for Runtime {
    fn default() -> Self {
        let domain = Domain::SoloA;
        let policy = direct::find(domain).expect("A can use the resource alone");
        Self {
            domain,
            path: Path::Direct(policy),
            stats: Stats::default(),
        }
    }
}

impl Runtime {
    pub fn domain(&self) -> Domain {
        self.domain
    }
    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// Active table ID and state. Exposes no handle to the deployed table.
    pub fn controller(&self) -> Option<(u32, u8)> {
        match &self.path {
            Path::Direct(_) => None,
            Path::Mediated(arb) => Some((arb.table.id(), arb.state)),
        }
    }

    /// Replace the external admission contract. The environment must enforce
    /// it for the whole epoch. No round or grant occurs during this call.
    pub fn configure(&mut self, domain: Domain) -> Result<Change, Error> {
        if let Some(policy) = direct::find(domain) {
            return Ok(self.install_direct(domain, policy));
        }
        // Reasserting an unchanged contract must not reset alternation.
        if self.domain == domain {
            return Ok(Change::Unchanged);
        }
        let table = synthesis::synthesize().ok_or(Error::NoController)?;
        self.stats.deployments = self
            .stats
            .deployments
            .checked_add(1)
            .ok_or(Error::CounterLimit)?;
        self.path = Path::Mediated(Arbiter { table, state: 0 });
        self.domain = domain;
        Ok(Change::Deployed)
    }

    /// Ask for removal without changing the current contract. Uses the
    /// same feasibility test as automatic retirement after revocation.
    pub fn try_retire(&mut self) -> Result<Change, Error> {
        let policy = direct::find(self.domain).ok_or(Error::RequiresArbitration)?;
        Ok(self.install_direct(self.domain, policy))
    }

    fn install_direct(&mut self, domain: Domain, policy: Policy) -> Change {
        if self.domain == domain {
            return Change::Unchanged;
        }
        let change = if matches!(self.path, Path::Mediated(_)) {
            // Each retirement corresponds to a preceding deployment.
            self.stats.retirements += 1;
            Change::Retired
        } else {
            Change::Direct
        };
        self.path = Path::Direct(policy);
        self.domain = domain;
        change
    }

    /// Requests expire at the end of this call. All error paths preserve
    /// the last committed state. No device operation survives a round.
    pub fn step(&mut self, input: Request) -> Result<Grant, Error> {
        if !self.domain.admits(input) {
            return Err(Error::OutsideDomain);
        }
        // All other per-round counts are bounded above by this one.
        self.stats.rounds = self
            .stats
            .rounds
            .checked_add(1)
            .ok_or(Error::CounterLimit)?;
        let grant = match &mut self.path {
            Path::Direct(p) => p.output(input).expect("admitted direct policy"),
            Path::Mediated(arb) => arb.grant(input, &mut self.stats.arbiter_calls),
        };
        match grant {
            Grant::A => self.stats.grants_a += 1,
            Grant::B => self.stats.grants_b += 1,
            Grant::None => {}
        }
        Ok(grant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counters_never_wrap_or_partially_apply_a_transition() {
        let mut rt = Runtime::default();
        rt.stats.deployments = u64::MAX;
        rt.stats.retirements = u64::MAX;
        assert_eq!(rt.configure(Domain::Shared), Err(Error::CounterLimit));
        assert_eq!(rt.domain(), Domain::SoloA);
        assert_eq!(rt.controller(), None);
        let mut rt = Runtime::default();
        rt.configure(Domain::Shared).unwrap();
        rt.stats.rounds = u64::MAX;
        let before = (rt.stats(), rt.controller());
        assert_eq!(rt.step(Request::Both), Err(Error::CounterLimit));
        assert_eq!((rt.stats(), rt.controller()), before);
    }
}
