//! Run the Milestone 2 lifecycle or inspect a synthesized table by profile ID.
use arbiter_synthesis::bundles::{
    check, synthesize, Bundle, Error, Profile, Runtime, MASKS, PROFILES,
};
use std::env;

fn names(mask: u8) -> String {
    if mask == 0 {
        return "-".into();
    }
    "ABCD"
        .chars()
        .enumerate()
        .filter_map(|(i, c)| (mask & (1 << i) != 0).then_some(c))
        .collect()
}

fn inspect(id: u16, p: Profile) {
    let plan = synthesize(p);
    check(&plan).unwrap();
    println!(
        "profile={id} clients={} direct={} minimum_groups={}",
        names(p.active()),
        p.direct(),
        plan.minimum_groups()
    );
    println!("phase  request  grant  next");
    for phase in 0..plan.states() {
        for r in 0..MASKS {
            if let Some(e) = plan.edge(phase, r) {
                println!(
                    "{phase:>5}  {:<7}  {:<5}  {:>4}",
                    names(r),
                    names(e.grant),
                    e.next
                );
            }
        }
    }
}

fn configure(rt: &mut Runtime, codes: [u8; 4]) {
    let p = Profile::new(codes.map(|c| Bundle::from_code(c).unwrap()));
    let change = rt.configure(p).unwrap();
    let groups: Vec<_> = rt.plan().groups().iter().copied().map(names).collect();
    if groups.is_empty() {
        println!("  {codes:?} {change:?}");
    } else {
        println!("  {codes:?} {change:?} {}", groups.join(" / "));
    }
}

fn step(rt: &mut Runtime, request: u8) {
    let phase = rt.phase().map_or_else(|| "-".into(), |s| s.to_string());
    let grant = rt.step(request).unwrap();
    let stats = rt.stats();
    println!(
        "{:>5}  {phase:>5}  {:<7}  {:<5}  {:>5}  {:?}",
        stats.rounds,
        names(request),
        names(grant),
        stats.arbiter_calls,
        stats.grants
    );
}

fn demo() {
    let mut rt = Runtime::default();
    println!("round  phase  request  grant  calls  completed [A, B, C, D]");
    configure(&mut rt, [1, 2, 2, 4]);
    step(&mut rt, 15);
    configure(&mut rt, [1, 9, 4, 2]);
    step(&mut rt, 15);
    step(&mut rt, 0);
    assert_eq!(rt.try_retire(), Err(Error::RequiresArbitration));
    println!("  early retirement rejected");
    configure(&mut rt, [1, 9, 4, 2]);
    step(&mut rt, 15);
    for codes in [[2, 2, 2, 4], [1; 4]] {
        configure(&mut rt, codes);
        for _ in 0..rt.plan().states() {
            step(&mut rt, 15);
        }
    }
    configure(&mut rt, [4; 4]);
    step(&mut rt, 15);
    configure(&mut rt, [4, 4, 4, 0]);
    assert_eq!(rt.step(15), Err(Error::OutsideDomain));
    println!("  revoked D rejected");
    step(&mut rt, 7);
    let s = rt.stats();
    println!(
        "deployments={} retirements={} calls={}",
        s.deployments, s.retirements, s.arbiter_calls
    );
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() {
        return demo();
    }
    if let [arg] = &args[..] {
        if let Ok(id) = arg.parse::<u16>() {
            if let Some(p) = Profile::from_id(id) {
                return inspect(id, p);
            }
        }
    }
    eprintln!("usage: bundles [profile-id] (0 to {})", PROFILES - 1);
    std::process::exit(2);
}
