//! Exhaustive host run. Includes every illegal output and unreachable row.
#![forbid(unsafe_code)]

use arbiter_synthesis::{
    direct::Policy,
    model::Domain,
    synthesis::{synthesize, Table, Width},
    verify,
};

fn main() {
    for (overlap, domain) in [(false, Domain::Disjoint), (true, Domain::Shared)] {
        let ids: Vec<_> = Policy::all()
            .filter(|p| p.counterexample(domain).is_none())
            .map(Policy::id)
            .collect();
        println!("direct overlap={overlap} tested=16 valid={ids:?}");
    }
    let mut first = None;
    for width in Width::ALL {
        let mut ids = Vec::new();
        for id in 0..width.count() {
            let table = Table::from_id(width, id).unwrap();
            if verify::check(&table).is_ok() {
                first.get_or_insert((width, id));
                ids.push(id);
            }
        }
        println!(
            "controller states={} tested={} valid={ids:?}",
            width.states(),
            width.count()
        );
    }
    assert_eq!(synthesize().map(|t| (t.width(), t.id())), first);
}
