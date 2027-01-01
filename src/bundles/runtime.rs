//! Replace admission contracts between completed, atomic rounds.
use super::{check, synthesize, Plan, Profile, Violation, CLIENTS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Unchanged,
    Direct,
    Deployed,
    /// Install a new arbiter in place of the old one at the same boundary.
    Replaced,
    Retired,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    OutsideDomain,
    RequiresArbitration,
    InvalidPlan(Violation),
    CounterLimit,
}

/// Historical measurements only. No scheduling decision reads them.
/// A replacement counts as one retirement and one deployment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub rounds: u64,
    pub grants: [u64; CLIENTS],
    pub deployments: u64,
    pub retirements: u64,
    pub arbiter_calls: u64,
}

pub struct Runtime {
    plan: Plan,
    phase: u8,
    stats: Stats,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            plan: synthesize(Profile::default()),
            phase: 0,
            stats: Stats::default(),
        }
    }
}

impl Runtime {
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub fn phase(&self) -> Option<u8> {
        self.plan.mediated().then_some(self.phase)
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// Verify before replacing live state. The new contract starts at
    /// phase zero. Reasserting the existing one preserves its obligations.
    pub fn configure(&mut self, profile: Profile) -> Result<Change, Error> {
        if profile == self.plan.profile() {
            return Ok(Change::Unchanged);
        }
        let plan = synthesize(profile);
        check(&plan).map_err(Error::InvalidPlan)?;
        let old = self.plan.mediated();
        let new = plan.mediated();
        let change = match (old, new) {
            (false, false) => Change::Direct,
            (false, true) => Change::Deployed,
            (true, true) => Change::Replaced,
            (true, false) => Change::Retired,
        };
        if new {
            self.stats.deployments = self
                .stats
                .deployments
                .checked_add(1)
                .ok_or(Error::CounterLimit)?;
        }
        // A live controller always has a corresponding deployment.
        if old {
            self.stats.retirements += 1;
        }
        self.plan = plan;
        self.phase = 0;
        Ok(change)
    }

    /// Quiet intervals cannot change feasibility. Only a new admission
    /// contract can turn an incompatible profile into a compatible one.
    pub fn try_retire(&self) -> Result<Change, Error> {
        if self.plan.profile().direct() {
            Ok(Change::Unchanged)
        } else {
            Err(Error::RequiresArbitration)
        }
    }

    /// Return the clients whose whole bundles were granted. Requests
    /// expire at the boundary. Errors leave the phase and counts intact.
    pub fn step(&mut self, request: u8) -> Result<u8, Error> {
        if !self.plan.profile().admits(request) {
            return Err(Error::OutsideDomain);
        }
        // Each per-client grant count and the call count are <= rounds.
        self.stats.rounds = self
            .stats
            .rounds
            .checked_add(1)
            .ok_or(Error::CounterLimit)?;
        let grant = if self.plan.mediated() {
            let edge = self
                .plan
                .edge(self.phase, request)
                .expect("verified transition");
            self.stats.arbiter_calls += 1;
            self.phase = edge.next;
            edge.grant
        } else {
            request
        };
        for (i, count) in self.stats.grants.iter_mut().enumerate() {
            if grant & (1 << i) != 0 {
                *count += 1;
            }
        }
        Ok(grant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_limit_cannot_partially_replace_a_controller_or_commit_a_round() {
        let mut rt = Runtime::default();
        let old = Profile::from_id(13).unwrap();
        rt.configure(old).unwrap();
        rt.step(3).unwrap();
        rt.stats.deployments = u64::MAX;
        rt.stats.retirements = u64::MAX - 1;
        rt.stats.rounds = u64::MAX;
        let before = (rt.stats(), rt.phase());
        assert_eq!(
            rt.configure(Profile::from_id(157).unwrap()),
            Err(Error::CounterLimit)
        );
        assert_eq!(rt.step(3), Err(Error::CounterLimit));
        assert_eq!(rt.plan().profile(), old);
        assert_eq!((rt.stats(), rt.phase()), before);
        // Retirement is still possible even at the deployment limit.
        assert_eq!(
            rt.configure(Profile::from_id(26).unwrap()),
            Ok(Change::Retired)
        );
        assert_eq!(rt.stats.retirements, u64::MAX);
        assert_eq!(rt.configure(old), Err(Error::CounterLimit));
        assert_eq!(rt.phase(), None);
    }
}
