//! Exercise the public runtime. Only the admission contract and request
//! stream are supplied by the driver. No grant policy or table is supplied.
#![forbid(unsafe_code)]

use arbiter_synthesis::{
    model::{Domain, Grant, Request},
    runtime::{Error, Runtime},
};

#[derive(Default)]
struct Work {
    completed: u64,
    sum: u64,
}

impl Work {
    fn advance(&mut self) {
        self.completed += 1;
        self.sum += self.completed;
    }
}

#[derive(Default)]
struct Trial {
    runtime: Runtime,
    a: Work,
    b: Work,
}

impl Trial {
    fn configure(&mut self, domain: Domain) {
        let change = self.runtime.configure(domain).expect("admissible domain");
        println!("  {domain:?} -> {change:?}");
        if let Some((id, state)) = self.runtime.controller() {
            println!("  table {id}, state {state}");
        }
    }

    fn round(&mut self, input: Request) {
        let grant = self.runtime.step(input).expect("legal requests");
        match grant {
            Grant::A => self.a.advance(),
            Grant::B => self.b.advance(),
            Grant::None => {}
        }
        let stats = self.runtime.stats();
        assert_eq!(
            (stats.grants_a, stats.grants_b),
            (self.a.completed, self.b.completed)
        );
        println!(
            "{:>5}  {:<5}  {:<5}  {:>5}  {:>5}  {:>5}",
            stats.rounds,
            format!("{input:?}"),
            format!("{grant:?}"),
            self.a.completed,
            self.b.completed,
            stats.arbiter_calls
        );
    }
}

fn main() {
    use Request::{Both, Idle, A, B};
    let mut trial = Trial::default();
    println!("round  input  grant  A ops  B ops  calls");
    trial.round(A);
    trial.configure(Domain::Disjoint);
    trial.round(B);
    trial.round(A);
    for _ in 0..2 {
        trial.configure(Domain::Shared);
        for input in [Both, A, Idle] {
            trial.round(input);
        }
        let before = (trial.runtime.stats(), trial.runtime.controller());
        assert_eq!(trial.runtime.try_retire(), Err(Error::RequiresArbitration));
        assert_eq!((trial.runtime.stats(), trial.runtime.controller()), before);
        println!("  early retirement rejected");
        trial.round(Both);
        trial.configure(Domain::SoloA);
        assert_eq!(trial.runtime.controller(), None);
        let calls = trial.runtime.stats().arbiter_calls;
        assert_eq!(trial.runtime.step(B), Err(Error::OutsideDomain));
        println!("  revoked B rejected");
        trial.round(A);
        assert_eq!(trial.runtime.stats().arbiter_calls, calls);
    }
    let stats = trial.runtime.stats();
    println!(
        "deployments={} retirements={} calls={}",
        stats.deployments, stats.retirements, stats.arbiter_calls
    );
    println!("A sum={} B sum={}", trial.a.sum, trial.b.sum);
}
