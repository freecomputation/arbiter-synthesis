// Append to src/bin/ring_reference.rs in a temporary file and compile with
// rustc --test as described in research/contest-distance.md. The oracle
// supplies the full graph and partitions. There is no call to ring_counts.

#[test]
fn contested_grants_to_reach_states_and_classes() {
    use std::collections::VecDeque;

    let mut graphs = 0;
    let mut states = 0;
    let mut transitions = 0;
    println!("budgets,mode,states_at_two,compact_at_two,detailed_at_two");
    for n in 1..=5 {
        let variants = if n < 5 { 1 << n } else { 1 };
        for bits in 0..variants {
            let digits: String = (0..n)
                .map(|i| if bits & (1 << i) == 0 { '1' } else { '2' })
                .collect();
            for mode in [Mode::None, Mode::Standard, Mode::Holder] {
                let protocol = Protocol::new(&digits, mode);
                let g = Graph::explore(&protocol);
                graphs += 1;
                states += g.states.len();
                transitions += g.edges.len();
                let mut cost = vec![usize::MAX; g.states.len()];
                cost[0] = 0;
                let mut queue = VecDeque::from([0usize]);
                while let Some(from) = queue.pop_front() {
                    let start = from * g.width;
                    let contention = g.states[from].waiting.count_ones() >= 2;
                    for &(reply, to) in &g.edges[start..start + g.width] {
                        let charge = contention && matches!(reply, Ok(Some(_)));
                        let new = cost[from] + usize::from(charge);
                        if new < cost[to] {
                            cost[to] = new;
                            if charge {
                                queue.push_back(to);
                            } else {
                                queue.push_front(to);
                            }
                        }
                    }
                }

                // Check zero-cost paths and upper bounds via the graph alone.
                assert!(cost.iter().all(|&d| d <= 2));
                for (s, &d) in g.states.iter().zip(&cost) {
                    assert_eq!(s.pointer == 0, d == 0);
                }
                let classes = |detailed| {
                    let partition = g.refine(detailed);
                    let mut best = vec![usize::MAX; partition.count];
                    for (id, &d) in partition.ids.into_iter().zip(&cost) {
                        best[id] = best[id].min(d);
                    }
                    assert!(best.iter().all(|&d| d <= 2));
                    best.into_iter().filter(|&d| d == 2).count()
                };
                let raw = cost.iter().filter(|&&d| d == 2).count();
                let compact = classes(false);
                let detailed = classes(true);
                println!("{digits},{},{raw},{compact},{detailed}", mode.name());

                let x = &protocol.budgets;
                let raw_two = n >= 4 || n == 3 && x[0] >= 2;
                let class_two = match n {
                    1 | 2 => false,
                    3 => x[0] >= 2 && x[1] >= 2,
                    4 => x[0] >= 2 || x[2] >= 2,
                    _ => true,
                };
                assert_eq!(raw > 0, raw_two, "{digits} {mode:?}");
                assert_eq!(compact > 0, class_two, "{digits} {mode:?}");
                assert_eq!(detailed > 0, class_two, "{digits} {mode:?}");
            }
        }
    }
    assert_eq!(graphs, 93);
    eprintln!("{graphs} graphs, {states} states, {transitions} transitions");
}
