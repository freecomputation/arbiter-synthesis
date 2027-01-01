//! Grants reserve resources until a matching completion or trusted fence.
//! All events are serialized by exclusive access to one live runtime.
//! The catalog fixes what each client uses. Admission may change at any time.
use crate::bundles::{check, synthesize, Plan, Profile, Violation, CLIENTS};

/// A device tag, scoped to this runtime. Client numbers are zero-based.
/// Tags identify completions, they do not authenticate their source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ticket {
    pub client: u8,
    pub serial: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Error {
    InvalidClient,
    OutsideDomain,
    Busy,
    SerialLimit,
    StaleCompletion,
    StaleFence,
    NotFailed,
    InvalidPlan(Violation),
}

#[derive(Debug, Eq, PartialEq)]
pub struct Runtime {
    catalog: Profile,
    plan: Plan,
    phase: u8,
    pending: u8,
    held: u8,
    failed: u8,
    issued: [u64; CLIENTS],
    limit: u64,
}

fn bit(client: u8) -> Result<u8, Error> {
    if client < CLIENTS as u8 {
        Ok(1 << client)
    } else {
        Err(Error::InvalidClient)
    }
}

impl Runtime {
    /// All clients start disabled. Serials never wrap or get reused.
    pub fn new(catalog: Profile) -> Self {
        Self::with_limit(catalog, u64::MAX)
    }

    /// Limit the number of issues per client, e.g. for finite exploration.
    pub fn with_limit(catalog: Profile, limit: u64) -> Self {
        Self {
            catalog,
            plan: synthesize(Profile::default()),
            phase: 0,
            pending: 0,
            held: 0,
            failed: 0,
            issued: [0; CLIENTS],
            limit,
        }
    }

    pub fn admitted(&self) -> u8 {
        self.plan.profile().active()
    }
    pub fn phase(&self) -> Option<u8> {
        self.plan.mediated().then_some(self.phase)
    }
    pub fn pending(&self) -> u8 {
        self.pending
    }
    pub fn held(&self) -> u8 {
        self.held
    }
    pub fn failed(&self) -> u8 {
        self.failed
    }
    pub fn issued(&self) -> [u64; CLIENTS] {
        self.issued
    }

    /// Replace the admission contract. Revocation cancels queued requests
    /// only. Even removing the entire table leaves live device grants intact.
    pub fn configure(&mut self, admitted: u8) -> Result<(), Error> {
        if !self.catalog.admits(admitted) || admitted & self.failed != 0 {
            return Err(Error::OutsideDomain);
        }
        if admitted != self.admitted() {
            let next = synthesize(self.catalog.restrict(admitted));
            check(&next).map_err(Error::InvalidPlan)?;
            self.plan = next;
            self.pending &= admitted;
            self.phase = 0;
        }
        Ok(())
    }

    /// Enqueue a nonempty client mask atomically. Each client may have
    /// at most one request queued or one operation in flight.
    pub fn submit(&mut self, clients: u8) -> Result<(), Error> {
        if clients == 0 || !self.plan.profile().admits(clients) {
            return Err(Error::OutsideDomain);
        }
        if clients & (self.pending | self.held) != 0 {
            return Err(Error::Busy);
        }
        for (i, &serial) in self.issued.iter().enumerate() {
            if clients & (1 << i) != 0 && serial == self.limit {
                return Err(Error::SerialLimit);
            }
        }
        self.pending |= clients;
        Ok(())
    }

    /// Attempt one issue. Hold the entire proposed batch if any part
    /// conflicts with a previous grant. A blocked issue consumes no turn.
    pub fn dispatch(&mut self) -> [Option<Ticket>; CLIENTS] {
        let mut batch = [None; CLIENTS];
        let (grant, next) = if self.plan.mediated() {
            let e = self
                .plan
                .edge(self.phase, self.pending)
                .expect("admitted pending set");
            (e.grant, e.next)
        } else {
            (self.pending, 0)
        };
        // The live plan knows only today's clients. The original catalog
        // also accounts for retired clients still using the resource.
        if !self.catalog.feasible(self.held | grant) {
            return batch;
        }
        for (i, ticket) in batch.iter_mut().enumerate() {
            if grant & (1 << i) != 0 {
                self.issued[i] += 1; // checked on enqueue, single outstanding slot
                *ticket = Some(Ticket {
                    client: i as u8,
                    serial: self.issued[i],
                });
            }
        }
        self.pending &= !grant;
        self.held |= grant;
        self.phase = next;
        batch
    }

    /// Normal completion is valid even after revocation or client failure.
    pub fn complete(&mut self, tag: Ticket) -> Result<(), Error> {
        let mask = bit(tag.client)?;
        if self.held & mask == 0 || self.issued[tag.client as usize] != tag.serial {
            return Err(Error::StaleCompletion);
        }
        self.held &= !mask;
        Ok(())
    }

    /// A failed client loses admission. Its device can still be active.
    pub fn fail(&mut self, client: u8) -> Result<(), Error> {
        let mask = bit(client)?;
        if (self.admitted() | self.held) & mask == 0 || self.failed & mask != 0 {
            return Err(Error::OutsideDomain);
        }
        self.configure(self.admitted() & !mask)?;
        self.failed |= mask;
        Ok(())
    }

    /// A trusted device reports that all of this failed client's old
    /// operations have stopped. Must never be inferred from elapsed time.
    /// Explicit readmission is required to start work again.
    pub fn confirm_fence(&mut self, client: u8, through: u64) -> Result<(), Error> {
        let mask = bit(client)?;
        if self.failed & mask == 0 {
            return Err(Error::NotFailed);
        }
        if through != self.issued[client as usize] {
            return Err(Error::StaleFence);
        }
        self.held &= !mask;
        self.failed &= !mask;
        Ok(())
    }
}
