//! Exhaustive Milestone 2 census. Use --csv for per-profile comparison.
use arbiter_synthesis::bundles::{check, synthesize, Profile, CLIENTS, MASKS, PROFILES};
use std::env;

fn main() {
    let csv = match &env::args().skip(1).collect::<Vec<_>>()[..] {
        [] => false,
        [arg] if arg == "--csv" => true,
        _ => {
            eprintln!("usage: bundle_census [--csv]");
            std::process::exit(2);
        }
    };
    let mut counts = [0u32; CLIENTS + 1];
    let mut policies = 0u32;
    let mut edges = 0u32;
    let mut mediated = 0u32;
    for id in 0..PROFILES {
        let profile = Profile::from_id(id).unwrap();
        let plan = synthesize(profile);
        check(&plan).unwrap_or_else(|e| panic!("profile {id} failed {e:?}"));
        let k = plan.minimum_groups();
        counts[k as usize] += 1;
        edges += u32::from(plan.states()) << profile.active().count_ones();
        mediated += u32::from(plan.mediated());
        policies += u32::from(profile.direct_policies());
        if csv {
            let mut feasible = 0u16;
            for m in 0..MASKS {
                if profile.feasible(m) {
                    feasible |= 1 << m;
                }
            }
            println!(
                "{id},{},{feasible},{k},{}",
                profile.active(),
                profile.direct_policies()
            );
        }
    }
    if !csv {
        println!("profiles {PROFILES}");
        println!(
            "direct (including empty) {}",
            u32::from(PROFILES) - mediated
        );
        println!("mediated {mediated}");
        println!("valid local policies across profiles {policies}");
        for (k, n) in counts.iter().enumerate() {
            println!("minimum groups {k} profiles {n}");
        }
        println!("verified phase/request pairs (including direct) {edges}");
    }
}
