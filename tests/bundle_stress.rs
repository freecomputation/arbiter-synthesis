use arbiter_synthesis::bundles::{Bundle, Change, Error, Profile, Runtime, Stats};

fn profile(codes: [u8; 4]) -> Profile {
    Profile::new(codes.map(|c| Bundle::from_code(c).unwrap()))
}

#[test]
fn four_computations_survive_replacement_retirement_and_readmission() {
    const ALL: u8 = 0b1111;
    let mut rt = Runtime::default();
    let mut progress = [0u64; 4];
    let mut sums = [0u64; 4];

    for cycle in 1..=1024 {
        // Each client resumes its own sum of squares only on a grant.
        let mut run = |rt: &mut Runtime, request| {
            let grant = rt.step(request).unwrap();
            for i in 0..4 {
                if grant & (1 << i) != 0 {
                    progress[i] += 1;
                    sums[i] += progress[i].pow(2);
                }
            }
            grant
        };

        assert_eq!(rt.configure(profile([1, 2, 2, 4])), Ok(Change::Direct));
        assert_eq!(run(&mut rt, ALL), ALL);

        // B conflicts with A over X and C over Y. D can join either group.
        assert_eq!(rt.configure(profile([1, 9, 4, 2])), Ok(Change::Deployed));
        let first = run(&mut rt, ALL);
        assert_eq!(rt.phase(), Some(1));
        assert_eq!(run(&mut rt, 0), 0);
        assert_eq!(rt.try_retire(), Err(Error::RequiresArbitration));
        assert_eq!(run(&mut rt, 0b1100), 0b1100);
        assert_eq!(rt.phase(), Some(1));
        let mut groups = [first, run(&mut rt, ALL)];
        groups.sort_unstable();
        assert_eq!(groups, [0b1010, 0b1101]);

        // Replace the two groups with four exclusive turns.
        assert_eq!(rt.configure(profile([1; 4])), Ok(Change::Replaced));
        assert_eq!(rt.phase(), Some(0));
        assert_eq!(run(&mut rt, 0b1000), 0b1000);
        let mut turns = [0; 4].map(|_| run(&mut rt, ALL));
        turns.sort_unstable();
        assert_eq!(turns, [1, 2, 4, 8]);
        assert_eq!(rt.phase(), Some(0));

        assert_eq!(rt.configure(profile([1, 2, 2, 0])), Ok(Change::Retired));
        assert_eq!(rt.phase(), None);
        let before = rt.stats();
        assert_eq!(rt.step(ALL), Err(Error::OutsideDomain)); // D revoked
        assert_eq!(rt.stats(), before);
        assert_eq!(run(&mut rt, 0b0110), 0b0110);
        assert_eq!(rt.stats().arbiter_calls, before.arbiter_calls);

        let grants = [3, 4, 5, 6].map(|n| n * cycle);
        assert_eq!(progress, grants);
        assert_eq!(sums, grants.map(|n| n * (n + 1) * (2 * n + 1) / 6));
        assert_eq!(
            rt.stats(),
            Stats {
                rounds: 11 * cycle,
                grants,
                deployments: 2 * cycle,
                retirements: 2 * cycle,
                arbiter_calls: 9 * cycle,
            }
        );
    }
}
