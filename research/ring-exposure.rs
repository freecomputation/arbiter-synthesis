// Append to a temporary copy of src/bin/ring_reference.rs and compile with
// rustc --edition=2021 --test -O -C overflow-checks=yes. No analytic counter
// or proposed equivalence enters the computation of actual separating depths.

#[test]
fn separation_of_spent_admissions() {
    use std::collections::VecDeque;

    // Pass t identifies states with equal compact replies through length t.
    // Each symbol codes a rejection, a success, or one particular winner.
    // The first pass in which a pair splits is its shortest experiment.
    fn rounds(g: &Graph) -> Vec<Vec<usize>> {
        let n = g.states.len();
        let mut history = vec![vec![0; n]];
        loop {
            let old = history.last().unwrap();
            let mut groups = HashMap::new();
            let mut new = Vec::with_capacity(n);
            for row in g.edges.chunks_exact(g.width) {
                let signature: Vec<_> = row
                    .iter()
                    .map(|&(reply, dest)| {
                        let symbol = match reply {
                            Err(_) => 0,
                            Ok(None) => 1,
                            Ok(Some((winner, _))) => 2 + usize::from(winner),
                        };
                        n * symbol + old[dest]
                    })
                    .collect();
                let id = groups.len();
                new.push(*groups.entry(signature).or_insert(id));
            }
            if &new == old {
                return history;
            }
            history.push(new);
        }
    }

    fn spent(p: &Protocol, s: &State) -> u8 {
        p.budgets.iter().enumerate().fold(0, |mask, (i, &limit)| {
            mask | (u8::from(s.issued[i] == limit) << i)
        })
    }

    fn first(n: usize, mask: u8, pointer: u8) -> Option<usize> {
        (0..n)
            .map(|i| (i + usize::from(pointer)) % n)
            .find(|&i| mask & (1 << i) != 0)
    }

    fn turn(p: &Protocol, s: &State) -> Option<usize> {
        first(p.budgets.len(), s.admitted & !spent(p, s), s.pointer)
    }

    // Independent prediction for the length of a shortest path to a
    // nondefault turn. A queued leading client with only one issue left
    // must issue and release. No more than one submission is needed
    // after that prefix, since masks are submitted atomically.
    fn predicted_approach(p: &Protocol, s: &State) -> Option<usize> {
        let live: Vec<_> = (0..p.budgets.len())
            .filter(|&i| s.admitted & (1 << i) != 0 && s.issued[i] < p.budgets[i])
            .collect();
        if turn(p, s) != live.first().copied() {
            return Some(0);
        }
        let queued = |i: usize| s.waiting & (1 << i) != 0;
        let left = |i: usize| p.budgets[i] - s.issued[i];
        let forced = live
            .iter()
            .take_while(|&&i| queued(i) && left(i) == 1)
            .count();
        let rest = &live[forced..];
        if rest.len() < 2 || (rest.len() == 2 && left(rest[0]) == 1) {
            return None;
        }
        let submit = rest.iter().filter(|&&i| queued(i)).count() < 2;
        Some(usize::from(s.held != 0) + 2 * forced + 1 + usize::from(submit))
    }

    // Reverse multi-source BFS. The unrestricted search permits every
    // command except Configure. The second also forbids failure reports
    // for spent clients, including any who become spent along the path.
    fn approach(p: &Protocol, g: &Graph, protect_spent: bool) -> Vec<Option<usize>> {
        let commands = p.inputs();
        let mut pred = vec![Vec::new(); g.states.len()];
        let mut queue = VecDeque::new();
        let mut distance = vec![None; g.states.len()];
        for (i, s) in g.states.iter().enumerate() {
            let exhausted = spent(p, s);
            if turn(p, s) != first(p.budgets.len(), s.admitted & !exhausted, 0) {
                distance[i] = Some(0);
                queue.push_back(i);
                continue;
            }
            let start = i * g.width;
            for (cmd, &(_, j)) in commands.iter().zip(&g.edges[start..start + g.width]) {
                if i == j || matches!(cmd, Input::Configure(_)) {
                    continue;
                }
                if protect_spent && matches!(cmd, Input::Fail(k) if exhausted & (1 << k) != 0) {
                    continue;
                }
                pred[j].push(i);
            }
        }
        while let Some(j) = queue.pop_front() {
            for &i in &pred[j] {
                if distance[i].is_none() {
                    distance[i] = Some(distance[j].unwrap() + 1);
                    queue.push_back(i);
                }
            }
        }
        distance
    }

    // Bins count pairs that never separate, pairs separating from a
    // default turn, and pairs starting at a nondefault turn respectively.
    let mut totals = [[0usize; 3]; 2];
    let mut graphs = 0;
    let mut states = 0;
    let mut transitions = 0;
    println!("budgets,mode,raw_never,raw_default,raw_nondefault,extra_never,extra_default,extra_nondefault");
    for &digits in CASES.iter().chain(FIVE.iter()) {
        for mode in [Mode::None, Mode::Holder] {
            let p = Protocol::new(digits, mode);
            let n = p.budgets.len();
            let g = Graph::explore(&p);
            graphs += 1;
            states += g.states.len();
            transitions += g.edges.len();
            let a = approach(&p, &g, false);
            assert_eq!(a, approach(&p, &g, true), "{digits} {mode:?}");
            let history = rounds(&g);
            let mut groups: HashMap<State, Vec<usize>> = HashMap::new();
            let mut bins = [[0usize; 3]; 2];
            for (i, s) in g.states.iter().enumerate() {
                assert_eq!(a[i], predicted_approach(&p, s), "{digits} {mode:?} {s:?}");
                // Group by every field except exhausted healthy admission
                // and normalize the pointer to the first live client.
                let mut key = *s;
                key.admitted &= !(spent(&p, s) & !s.failed);
                key.pointer = turn(&p, s).unwrap_or(n) as u8;
                let peers = groups.entry(key).or_default();
                for &j in peers.iter() {
                    let t = &g.states[j];
                    if s.admitted == t.admitted {
                        continue;
                    }
                    let extra = usize::from(s.pointer != t.pointer);
                    assert_eq!(a[i], a[j]);
                    let (bin, predicted) = match a[i] {
                        None => (0, None),
                        Some(0) => {
                            let same = first(n, s.waiting, s.pointer) == first(n, s.waiting, 0);
                            (2, Some(2 + usize::from(s.held != 0) + usize::from(same)))
                        }
                        Some(d) => (1, Some(d + 4)),
                    };
                    let actual = history.iter().position(|ids| ids[i] != ids[j]);
                    assert_eq!(actual, predicted, "{digits} {mode:?} {s:?} {t:?}");
                    bins[extra][bin] += 1;
                    totals[extra][bin] += 1;
                }
                peers.push(i);
            }
            let [[u, v, w], [x, y, z]] = bins;
            println!("{digits},{},{u},{v},{w},{x},{y},{z}", mode.name());
        }
    }
    assert_eq!(graphs, 42);
    assert!(totals[0].iter().all(|&x| x > 0));
    eprintln!("{graphs} graphs, {states} states, {transitions} edges, bins {totals:?}");
}
