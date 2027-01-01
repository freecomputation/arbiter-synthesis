//! Deterministic finite checks for docs/retention.md. Compile directly
//! with rustc --edition=2021 --test -O -C overflow-checks=yes.
#![forbid(unsafe_code)]
use std::collections::HashMap;

const INF: usize = usize::MAX;

struct Move {
    next: usize,
    tag: Vec<usize>,
}

struct Test {
    cost: usize,
    value: Vec<bool>,
}

// Each context offers one or more ordinary commands, and zero or more
// probes. A probe consumes the tag, eventually displaying a Boolean answer.
struct Model {
    k: usize,
    edges: Vec<Vec<Move>>,
    probes: Vec<Vec<Test>>,
}

impl Model {
    // Build a Mealy table in full. Rows q*2^k onward model the read delays.
    // At delay d, the d-th Read reveals the stored result. Other commands
    // stutter. A missing command is a no-op. All pre-probe states can serve
    // as independent initial histories.
    fn table(&self) -> Vec<Vec<(u8, usize)>> {
        let tags = 1 << self.k;
        let active = self.edges.len() * tags;
        let max_cost = self.probes.iter().flatten().map(|p| p.cost).max().unwrap();
        let moves = self.edges.iter().map(Vec::len).max().unwrap();
        let width = moves + self.probes.iter().map(Vec::len).max().unwrap() + 1;
        let read = width - 1;
        let after = |b: bool, left: usize| {
            if left == 0 {
                (1 + u8::from(b), active)
            } else {
                (0, active + 2 * left - 1 + usize::from(b))
            }
        };
        let mut table: Vec<_> = (0..=active + 2 * (max_cost - 1))
            .map(|id| vec![(0, id); width])
            .collect();
        for (x, entries) in self.edges.iter().enumerate() {
            for h in 0..tags {
                let row = &mut table[x * tags + h];
                for (i, e) in entries.iter().enumerate() {
                    row[i] = (0, e.next * tags + e.tag[h]);
                }
                for (i, p) in self.probes[x].iter().enumerate() {
                    row[moves + i] = after(p.value[h], p.cost - 1);
                }
            }
        }
        for left in 1..max_cost {
            for b in [false, true] {
                table[after(b, left).1][read] = after(b, left - 1);
            }
        }
        table
    }

    // Independently calculate all distances by pre-probe relaxation alone.
    fn predict(&self) -> Vec<usize> {
        let m = 1 << self.k;
        let mut d = vec![INF; self.edges.len() * m * m];
        for (x, probes) in self.probes.iter().enumerate() {
            for a in 0..m {
                for b in 0..m {
                    let pos = (x * m + a) * m + b;
                    for p in probes {
                        if p.value[a] != p.value[b] {
                            d[pos] = d[pos].min(p.cost);
                        }
                    }
                }
            }
        }
        loop {
            let mut changed = false;
            for (x, moves) in self.edges.iter().enumerate() {
                for e in moves {
                    for a in 0..m {
                        for b in 0..m {
                            let pos = (x * m + a) * m + b;
                            let to = (e.next * m + e.tag[a]) * m + e.tag[b];
                            let candidate = d[to].saturating_add(1);
                            if d[pos] > candidate {
                                d[pos] = candidate;
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                return d;
            }
        }
    }

    fn check(&self) -> (usize, Vec<usize>) {
        let m = 1 << self.k;
        let q = self.edges.len();
        let table = self.table();
        let d = self.predict();
        let mut classes = vec![0; table.len()];
        let mut horizon = 0;
        // At each refinement round check *every* same-context ordered pair.
        loop {
            for x in 0..q {
                for a in 0..m {
                    for b in 0..m {
                        let pos = (x * m + a) * m + b;
                        assert_eq!(
                            d[pos] > horizon,
                            classes[x * m + a] == classes[x * m + b],
                            "context {x}, tags {a} and {b}, horizon {horizon}"
                        );
                    }
                }
            }
            let mut ids = HashMap::new();
            let next: Vec<_> = table
                .iter()
                .map(|row| {
                    let key: Vec<_> = row.iter().map(|&(o, t)| (o, classes[t])).collect();
                    let fresh = ids.len();
                    *ids.entry(key).or_insert(fresh)
                })
                .collect();
            if next == classes {
                break;
            }
            classes = next;
            horizon += 1;
        }
        let longest = d.iter().copied().filter(|&v| v != INF).max().unwrap_or(0);
        assert!(longest <= horizon);
        let delay = self.probes.iter().flatten().map(|p| p.cost).max().unwrap();
        assert!(longest <= delay + q * (m - 1) - 1);
        if self
            .edges
            .iter()
            .flatten()
            .all(|e| e.tag.iter().enumerate().all(|(x, &y)| y & !x == 0))
        {
            assert!(longest <= delay + q * (2 * self.k - 1) - 1);
        }
        (longest, d)
    }
}

// Level 0 is empty. An interval starting at one-based s with i entries
// has level 2i-1 for odd s, 2i for even s. Nonintervals are fixed.
fn level(h: usize) -> Option<usize> {
    if h == 0 {
        return Some(0);
    }
    let off = h.trailing_zeros() as usize;
    let len = h.count_ones() as usize;
    (h >> off == (1 << len) - 1).then_some(2 * len - 1 + off % 2)
}

fn lower(h: usize, target: usize) -> usize {
    match level(h) {
        Some(j) if j >= target + 2 => {
            if target == 0 {
                return 0;
            }
            let mut off = h.trailing_zeros() as usize;
            if off % 2 == target % 2 {
                off += 1;
            }
            let bits = ((1 << target.div_ceil(2)) - 1) << off;
            assert_eq!(level(bits), Some(target));
            assert_eq!(bits & h, bits);
            bits
        }
        _ => h,
    }
}

#[derive(Clone, Copy, Debug)]
enum Family {
    Copy,
    Affine,
    Delete,
    Arbitrary,
}

fn sharp(f: Family, q: usize, k: usize, delay: usize) -> (Model, usize) {
    let m = 1 << k;
    let slots = match f {
        Family::Copy => 1,
        Family::Affine => k,
        Family::Delete => 2 * k - 1,
        Family::Arbitrary => m - 1,
    };
    // An idle lap action keeps the one-bit deletion example nonempty.
    let width = if matches!(f, Family::Delete) {
        (2 * k - 2).max(1)
    } else {
        1
    };
    let mut edges = vec![];
    let mut probes = vec![];
    for x in 0..q {
        let mut moves = vec![];
        for a in 0..width {
            let tag: Vec<_> = (0..m)
                .map(|h| {
                    if x + 1 < q {
                        h
                    } else {
                        match f {
                            Family::Copy => h,
                            Family::Affine => (h >> 1) | ((h & 1) << (k - 1)),
                            Family::Delete => lower(h, a),
                            Family::Arbitrary => (h + 1) % m,
                        }
                    }
                })
                .collect();
            moves.push(Move {
                next: (x + 1) % q,
                tag,
            });
        }
        edges.push(moves);
        let mut local = vec![];
        if x + 1 == q {
            let value = (0..m)
                .map(|h| match f {
                    Family::Copy | Family::Affine => h & 1 == 1,
                    Family::Delete | Family::Arbitrary => h == 0,
                })
                .collect();
            local.push(Test { cost: delay, value });
        }
        probes.push(local);
    }
    (Model { k, edges, probes }, delay + q * slots - 1)
}

#[test]
fn sharp_bounds() {
    let mut models = 0;
    println!("family,contexts,bits,local_delay,max_distance");
    for f in [
        Family::Copy,
        Family::Affine,
        Family::Delete,
        Family::Arbitrary,
    ] {
        for k in 1..=5 {
            for q in 1..=4 {
                for delay in [1, 2, 4] {
                    let (model, goal) = sharp(f, q, k, delay);
                    let (worst, d) = model.check();
                    assert_eq!(worst, goal, "{f:?} q={q} k={k} D={delay}");
                    let m = 1 << k;
                    let (a, b) = match f {
                        Family::Copy => (0, 1),
                        Family::Affine => (0, 1 << (k - 1)),
                        Family::Delete => (m - 1, m - 2),
                        Family::Arbitrary => (1, 2 % m),
                    };
                    assert_eq!(d[a * m + b], goal);
                    println!("{f:?},{q},{k},{delay},{worst}");
                    models += 1;
                }
            }
        }
    }
    assert_eq!(models, 240);
}

fn maps() -> Vec<Vec<usize>> {
    (0usize..256)
        .map(|n| (0..4).map(|j| (n >> (2 * j)) & 3).collect())
        .collect()
}

#[test]
fn exhaustive_two_bit_maps() {
    let all = maps();
    let deletions: Vec<_> = all
        .iter()
        .filter(|f| f.iter().enumerate().all(|(x, &y)| y & !x == 0))
        .collect();
    assert_eq!(deletions.len(), 16);
    let mut models = 0;
    let mut max_two_deletions = 0;
    for mask in 0..16 {
        let check = |moves: Vec<Move>| {
            Model {
                k: 2,
                edges: vec![moves],
                probes: vec![vec![Test {
                    cost: 1,
                    value: (0..4).map(|h| mask & (1 << h) != 0).collect(),
                }]],
            }
            .check()
            .0
        };
        for f in &all {
            check(vec![Move {
                next: 0,
                tag: f.clone(),
            }]);
            models += 1;
        }
        for &f in &deletions {
            for &g in &deletions {
                let d = check(vec![
                    Move {
                        next: 0,
                        tag: f.clone(),
                    },
                    Move {
                        next: 0,
                        tag: g.clone(),
                    },
                ]);
                max_two_deletions = max_two_deletions.max(d);
                models += 1;
            }
        }
    }
    assert_eq!(models, 8192);
    assert_eq!(max_two_deletions, 3);
}

#[test]
fn limited_comparisons_invalidate_the_coordinate_bound() {
    // Only comparison to 00 is offered. Delete bit 1, then test bit 0
    // indirectly. Even fixed drops cannot justify a coordinate observation.
    let model = Model {
        k: 2,
        edges: vec![vec![Move {
            next: 0,
            tag: vec![0, 1, 0, 1],
        }]],
        probes: vec![vec![Test {
            cost: 1,
            value: vec![true, false, false, false],
        }]],
    };
    assert_eq!(model.check().1[2 * 4 + 3], 2);
}

fn partitions() -> Vec<[usize; 4]> {
    let mut out = vec![];
    for b in 0..=1 {
        for c in 0..=b + 1 {
            for d in 0..=b.max(c) + 1 {
                out.push([0, b, c, d]);
            }
        }
    }
    out
}

#[test]
fn all_three_horizon_partitions_of_four_records() {
    fn refines(fine: &[usize; 4], coarse: &[usize; 4]) -> bool {
        (0..4).all(|a| (0..4).all(|b| fine[a] != fine[b] || coarse[a] == coarse[b]))
    }
    let partitions = partitions();
    assert_eq!(partitions.len(), 15);
    let mut models = 0;
    for p in &partitions {
        for q in partitions.iter().filter(|q| refines(q, p)) {
            for r in partitions.iter().filter(|r| refines(r, q)) {
                let mut tests = vec![];
                let chain = [p, q, r];
                for (i, part) in chain.iter().enumerate() {
                    for block in 0..=*part.iter().max().unwrap() {
                        tests.push(Test {
                            cost: i + 1,
                            value: part.iter().map(|&x| x == block).collect(),
                        });
                    }
                }
                let model = Model {
                    k: 2,
                    edges: vec![vec![]],
                    probes: vec![tests],
                };
                let (_, d) = model.check();
                for a in 0..4 {
                    for b in 0..4 {
                        let expected = chain
                            .iter()
                            .position(|p| p[a] != p[b])
                            .map_or(INF, |i| i + 1);
                        assert_eq!(d[a * 4 + b], expected);
                    }
                }
                models += 1;
            }
        }
    }
    assert_eq!(models, 154);
}

#[test]
fn affine_costs_and_rank() {
    // All two-bit affine maps (including translations), alternating two
    // contexts. The first tests bit 0 at cost 3, the second parity at cost 1.
    let affine: Vec<_> = maps()
        .into_iter()
        .filter(|f| f[3] == f[0] ^ f[1] ^ f[2])
        .collect();
    assert_eq!(affine.len(), 64);
    let mut models = 0;
    for f in &affine {
        for g in &affine {
            let model = Model {
                k: 2,
                edges: vec![
                    vec![Move {
                        next: 1,
                        tag: f.clone(),
                    }],
                    vec![Move {
                        next: 0,
                        tag: g.clone(),
                    }],
                ],
                probes: vec![
                    vec![Test {
                        cost: 3,
                        value: vec![false, true, false, true],
                    }],
                    vec![Test {
                        cost: 1,
                        value: vec![false, true, true, false],
                    }],
                ],
            };
            let (worst, d) = model.check();
            assert!(worst <= 6);
            // The pre-probe path is unique up to ignored stutters. Pull each
            // Boolean observation back to its two coefficients using 0,e1,e2.
            for start in 0..2 {
                for t in 0..=6 {
                    let mut x = start;
                    let mut points = [0, 1, 2];
                    let mut span = vec![0];
                    for steps in 0..t {
                        let p = &model.probes[x][0];
                        if steps + p.cost <= t {
                            let [b, u, v] = points.map(|i| p.value[i]);
                            let row = usize::from(b ^ u) | (usize::from(b ^ v) << 1);
                            if !span.contains(&row) {
                                for i in 0..span.len() {
                                    span.push(span[i] ^ row);
                                }
                            }
                        }
                        let edge = &model.edges[x][0];
                        points = points.map(|i| edge.tag[i]);
                        x = edge.next;
                    }
                    let blocks = (0..4)
                        .filter(|&a| (0..a).all(|b| d[(4 * start + a) * 4 + b] <= t))
                        .count();
                    assert_eq!(blocks, span.len());
                }
            }
            models += 1;
        }
    }
    assert_eq!(models, 4096);
}
