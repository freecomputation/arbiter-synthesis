//! Check the independence theorem without project dependencies.
//! See docs/independence.md for hypotheses and results/independence.md for scope.
#![forbid(unsafe_code)]

use std::collections::VecDeque;

fn bit(i: usize) -> usize {
    1 << i
}

// pred[j] is the bit set of strict predecessors of event j.
fn dependency(w: &[usize], independent: impl Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut pred = vec![0; w.len()];
    for j in 0..w.len() {
        for i in 0..j {
            if w[i] == w[j] || !independent(w[i], w[j]) {
                let earlier = bit(i) | pred[i];
                pred[j] |= earlier;
            }
        }
    }
    pred
}

fn ideals_and_width(pred: &[usize]) -> (Vec<usize>, usize) {
    let mut ideals = Vec::new();
    let mut width = 0;
    for subset in 0..bit(pred.len()) {
        let included = (0..pred.len()).filter(|&i| subset & bit(i) != 0);
        if included.clone().all(|i| pred[i] & !subset == 0) {
            ideals.push(subset);
        }
        if included.clone().all(|i| pred[i] & subset == 0) {
            width = width.max(subset.count_ones() as usize);
        }
    }
    assert!(ideals.len() >= bit(width) + pred.len() - width);
    (ideals, width)
}

// Join the endpoints of every ideal edge. Any edge whose endpoints
// are already connected would introduce a cycle, including a loop.
fn join(parent: &mut [usize], left: usize, right: usize) -> bool {
    let root = |mut a: usize| {
        while parent[a] != a {
            a = parent[a];
        }
        a
    };
    let a = root(left);
    let b = root(right);
    if a == b {
        return false;
    }
    parent[a] = b;
    true
}

const N: usize = 5;
type Map = [usize; N];
const ID: Map = [0, 1, 2, 3, 4];

fn map(mut code: usize) -> Map {
    std::array::from_fn(|_| {
        let digit = code % N;
        code /= N;
        digit
    })
}

fn commute(a: Map, b: Map) -> bool {
    (0..N).all(|i| a[b[i]] == b[a[i]])
}

fn apply(ops: &[Map], w: &[usize], subset: usize) -> Map {
    let mut image = ID;
    for (i, &a) in w.iter().enumerate() {
        if subset & bit(i) != 0 {
            image = image.map(|s| ops[a][s]);
        }
    }
    image
}

struct Plan {
    length: usize,
    image: Map,
    ideals: Vec<Map>,
}

// All words through length three. Start from a nonconstant binary
// observation on five states. At most three strict refinements remain.
// The sweep below checks the resulting partition is actually stable.
fn words(letters: usize) -> Vec<Vec<usize>> {
    assert!(letters == 2 || letters == 3);
    let mut list: Vec<Vec<usize>> = vec![Vec::new()];
    let mut i = 0;
    while i < list.len() {
        if list[i].len() < N - 2 {
            for a in 0..letters {
                let mut next = list[i].clone();
                next.push(a);
                list.push(next);
            }
        }
        i += 1;
    }
    list.sort_by_cached_key(|w| {
        let mut counts = [0; 3];
        for &a in w {
            counts[a] += 1;
        }
        (w.len(), counts)
    });
    assert!(list.len() <= 64);
    list
}

#[derive(Default)]
struct Stats {
    models: u64,
    pairs: u64,
    separated: u64,
    stronger: u64,
    equal: u64,
}

impl Stats {
    fn sweep(&mut self, ops: &[Map], list: &[Vec<usize>]) {
        self.models += 1;
        let plans: Vec<Plan> = list
            .iter()
            .map(|w| {
                let pred = dependency(w, |a, b| commute(ops[a], ops[b]));
                let (ideals, _) = ideals_and_width(&pred);
                Plan {
                    length: w.len(),
                    image: apply(ops, w, bit(w.len()) - 1),
                    ideals: ideals.iter().map(|&i| apply(ops, w, i)).collect(),
                }
            })
            .collect();

        // Complementing a binary test preserves every separation.
        for mask in 1..bit(N - 1) {
            let mut replies = [0u64; N];
            for (i, p) in plans.iter().enumerate() {
                for s in 0..N {
                    if mask & bit(p.image[s]) != 0 {
                        replies[s] |= 1u64 << i;
                    }
                }
            }
            let class = ID.map(|s| (0..=s).find(|&t| replies[t] == replies[s]).unwrap());
            let classes = (0..N).filter(|&s| class[s] == s).count();
            for a in ops {
                for s in 0..N {
                    assert_eq!(class[a[s]], class[a[class[s]]]);
                }
            }
            for s in 0..N {
                for t in s + 1..N {
                    self.pairs += 1;
                    let diff = replies[s] ^ replies[t];
                    if diff == 0 {
                        continue;
                    }
                    let plan = &plans[diff.trailing_zeros() as usize];
                    let mut parent = ID;
                    for image in &plan.ideals {
                        assert!(join(&mut parent, class[image[s]], class[image[t]]));
                    }
                    let edges = plan.ideals.len();
                    assert!(classes > edges);
                    self.separated += 1;
                    self.stronger += u64::from(edges > plan.length + 1);
                    self.equal += u64::from(edges + 1 == classes);
                }
            }
        }
    }

    fn report(&self, name: &str) {
        println!(
            "{name} models={} pairs={} separated={} extra_ideals={} tight={}",
            self.models, self.pairs, self.separated, self.stronger, self.equal
        );
    }
}

fn sweeps() {
    let maps: Vec<_> = (0..N.pow(N as u32)).map(map).collect();
    let binary = words(2);
    let mut full = Stats::default();
    for &a in &maps {
        for &b in &maps {
            if commute(a, b) {
                full.sweep(&[a, b], &binary);
            }
        }
    }
    full.report("commuting");
    // Independent reference enumeration of all ordered commuting pairs.
    assert_eq!(
        (
            full.models,
            full.pairs,
            full.separated,
            full.stronger,
            full.equal
        ),
        (71565, 10734750, 8298480, 9480, 1968560)
    );

    let ternary = words(3);
    let mut partial = Stats::default();
    let mut seed = 1727u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        maps[(seed as usize) % maps.len()]
    };
    for _ in 0..25000 {
        let (a, b, c) = (draw(), draw(), draw());
        let commuting = [commute(a, b), commute(a, c), commute(b, c)];
        if commuting.contains(&true) && commuting.contains(&false) {
            partial.sweep(&[a, b, c], &ternary);
        }
    }
    partial.report("partial");
    assert_eq!(partial.models, 484);
}

// Partition by terminal output, then refine by the successor blocks.
// No use of the theoretical number of ideals as a minimization rule.
fn classes(step: &[Vec<usize>], test: &[usize]) -> Vec<usize> {
    let mut c: Vec<_> = test.to_vec();
    loop {
        let next: Vec<_> = (0..c.len())
            .map(|i| {
                (0..=i)
                    .find(|&j| c[i] == c[j] && step.iter().all(|a| c[a[i]] == c[a[j]]))
                    .unwrap()
            })
            .collect();
        if next == c {
            return c;
        }
        c = next;
    }
}

fn poset_machine(pred: &[usize]) -> (usize, usize) {
    let n = pred.len();
    let (ideals, width) = ideals_and_width(pred);
    let sink = ideals.len();
    let mut index = vec![sink; bit(n)];
    for (i, &ideal) in ideals.iter().enumerate() {
        index[ideal] = i;
    }
    // One distinct label per event. An invalid prefix enters the sink.
    let step: Vec<Vec<_>> = (0..n)
        .map(|a| {
            let mut col = vec![sink; sink + 1];
            for (i, &ideal) in ideals.iter().enumerate() {
                if ideal & bit(a) == 0 {
                    col[i] = index[ideal | bit(a)];
                }
            }
            col
        })
        .collect();
    let mut test = vec![0; sink + 1];
    test[index[bit(n) - 1]] = 1;
    let c = classes(&step, &test);
    assert!(c.iter().enumerate().all(|(i, &v)| i == v));
    let independent = |a: usize, b: usize| a != b && pred[b] & bit(a) == 0 && pred[a] & bit(b) == 0;
    for a in 0..n {
        for b in a + 1..n {
            if independent(a, b) {
                for i in 0..=sink {
                    assert_eq!(step[a][step[b][i]], step[b][step[a][i]]);
                }
            }
        }
    }
    let word: Vec<_> = (0..n).collect();
    assert_eq!(dependency(&word, independent), pred);
    let mut dist = vec![usize::MAX; sink + 1];
    dist[0] = 0;
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        for a in &step {
            let t = a[i];
            if dist[t] == usize::MAX {
                dist[t] = dist[i] + 1;
                queue.push_back(t);
            }
        }
    }
    assert_eq!(dist[sink - 1], n);
    let mut parent: Vec<_> = (0..=sink).collect();
    for (i, &ideal) in ideals.iter().enumerate() {
        assert_eq!(dist[i], ideal.count_ones() as usize);
        let visit = |mut s: usize| {
            for (j, a) in step.iter().enumerate() {
                if ideal & bit(j) != 0 {
                    s = a[s];
                }
            }
            c[s]
        };
        assert!(join(&mut parent, visit(0), visit(sink)));
    }
    (width, sink)
}

fn posets() {
    let mut total = 0;
    for n in 1..=6 {
        let mut models = 0;
        let mut edges = 0;
        let mut width_tight = [0; 7];
        // All strict relations compatible with 0,1,...,n-1. Keep just
        // those that already contain their own transitive closure.
        for code in 0..bit(n * (n - 1) / 2) {
            let mut pred = vec![0; n];
            let mut cursor = code;
            for (j, p) in pred.iter_mut().enumerate() {
                *p = cursor & (bit(j) - 1);
                cursor >>= j;
            }
            let transitive =
                (0..n).all(|j| (0..j).all(|i| pred[j] & bit(i) == 0 || pred[i] & !pred[j] == 0));
            if !transitive {
                continue;
            }
            let (width, count) = poset_machine(&pred);
            models += 1;
            edges += count;
            if count == bit(width) + n - width {
                width_tight[width] += 1;
            }
        }
        assert!(width_tight[1..=n].iter().all(|&count| count > 0));
        println!(
            "events={n} posets={models} ideals={edges} width_tight={}",
            width_tight.iter().sum::<usize>()
        );
        assert_eq!(models, [0, 1, 2, 7, 40, 357, 4824][n]);
        total += models;
    }
    assert_eq!(total, 5231);
    println!("natural_posets={total}");
}

fn ties() {
    // State 2*i+p encodes a saturating countdown and a parity.
    let step: Vec<Vec<_>> = (0..2)
        .map(|a| {
            (0usize..12)
                .map(|s| 2 * (s / 2).saturating_sub(1) + ((s % 2) ^ a))
                .collect()
        })
        .collect();
    let test: Vec<_> = (0..12).map(|s| if s < 2 { 1 + s } else { 0 }).collect();
    let c = classes(&step, &test);
    assert!(c.iter().enumerate().all(|(s, &v)| s == v));
    assert!((0..12).all(|s| step[0][step[1][s]] == step[1][step[0][s]]));
    let apply = |mut s: usize, w: &[usize], subset: usize| {
        for (i, &a) in w.iter().enumerate() {
            if subset & bit(i) != 0 {
                s = step[a][s];
            }
        }
        s
    };
    for r in 0..=5 {
        for code in 0..bit(r) {
            let w: Vec<_> = (0..r).map(|i| (code >> i) & 1).collect();
            let observe = |s| test[apply(s, &w, bit(r) - 1)];
            assert_eq!(observe(10) != observe(11), r == 5);
        }
    }
    let check = |w: &[usize]| {
        let (ideals, _) = ideals_and_width(&dependency(w, |a, b| a != b));
        let mut parent: Vec<_> = (0..12).collect();
        let acyclic = ideals
            .iter()
            .all(|&i| join(&mut parent, apply(10, w, i), apply(11, w, i)));
        (ideals.len(), acyclic)
    };
    assert_eq!(check(&[0, 0, 1, 1, 1]), (12, false));
    assert_eq!(check(&[1, 1, 1, 1, 1]), (6, true));
    println!("tie classes=12 aabbb_ideals=12 forest=false bbbbb_ideals=6 forest=true");
}

fn main() {
    ties();
    posets();
    sweeps();
}
