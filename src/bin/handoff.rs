//! Compile a total finite Mealy table into a reachable behavioral quotient.
//! The compiler runs on the host. Its emitted module only needs core.
#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "handoff/tests.rs"]
mod tests;
#[path = "handoff/verify.rs"]
mod verify;

use std::collections::{BTreeMap, VecDeque};
use std::fmt::Write as _;
use std::io::Write as _;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Edge {
    next: usize,
    reply: usize,
}

#[derive(Debug)]
struct Machine {
    start: usize,
    rows: Vec<Vec<Edge>>,
}

fn number(s: &str) -> Result<usize, String> {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(n) = s.parse::<u32>() {
            return usize::try_from(n).map_err(|_| "integer too large".into());
        }
    }
    Err(format!("invalid unsigned 32-bit number {s:?}"))
}

impl Machine {
    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines().enumerate().filter_map(|(i, line)| {
            let clean = line.split('#').next()?.trim();
            (!clean.is_empty()).then_some((i + 1, clean))
        });
        let (_, header) = lines.next().ok_or("missing header")?;
        let fields: Vec<_> = header.split_whitespace().collect();
        let ["mealy", n, k, s] = fields.as_slice() else {
            return Err("expected mealy STATES COMMANDS START".into());
        };
        let (n, k, start) = (number(n)?, number(k)?, number(s)?);
        if n == 0 || k == 0 || start >= n {
            return Err("empty table or invalid start state".into());
        }
        // Do not size allocations from unverified declarations.
        let mut table = BTreeMap::new();
        for (line, row) in lines {
            let mut cells = row.split_whitespace();
            let id = number(cells.next().ok_or("missing state")?)?;
            if id >= n || table.contains_key(&id) {
                return Err(format!("line {line}: out-of-range or duplicate state {id}"));
            }
            let mut edges = Vec::new();
            for cell in cells {
                let (to, reply) = cell
                    .split_once('/')
                    .ok_or_else(|| format!("line {line}: expected NEXT/OUTPUT"))?;
                let next = number(to)?;
                if next >= n {
                    return Err(format!("line {line}: invalid target {next}"));
                }
                edges.push(Edge {
                    next,
                    reply: number(reply)?,
                });
            }
            if edges.len() != k {
                return Err(format!("line {line}: expected {k} transitions"));
            }
            table.insert(id, edges);
        }
        if table.len() != n {
            return Err(format!("expected {n} rows, found {}", table.len()));
        }
        Ok(Self {
            start,
            rows: table.into_values().collect(),
        })
    }

    fn reachable(&self) -> Vec<usize> {
        let mut seen = vec![false; self.rows.len()];
        let mut queue = VecDeque::from([self.start]);
        seen[self.start] = true;
        while let Some(s) = queue.pop_front() {
            for e in &self.rows[s] {
                if !seen[e.next] {
                    seen[e.next] = true;
                    queue.push_back(e.next);
                }
            }
        }
        (0..seen.len()).filter(|&i| seen[i]).collect()
    }

    fn minimize(&self, save_history: bool) -> Quotient {
        let live = self.reachable();
        let mut code = vec![None; self.rows.len()];
        for &s in &live {
            code[s] = Some(0);
        }
        let mut history = Vec::new();
        loop {
            let mut labels = BTreeMap::new();
            let mut reps = Vec::new();
            let mut next = vec![None; self.rows.len()];
            for &s in &live {
                let signature: Vec<_> = self.rows[s]
                    .iter()
                    .map(|e| (e.reply, code[e.next].expect("reachable successor")))
                    .collect();
                let id = labels.entry(signature).or_insert_with(|| {
                    let id = reps.len();
                    reps.push(s);
                    id
                });
                next[s] = Some(*id);
            }
            if code == next {
                let mut q = Quotient {
                    live,
                    code,
                    reps,
                    history,
                };
                if save_history {
                    q.history.push(q.code.clone());
                }
                return q;
            }
            if save_history {
                history.push(code);
            }
            code = next;
        }
    }
}

struct Quotient {
    live: Vec<usize>,
    code: Vec<Option<usize>>,
    reps: Vec<usize>,
    // history[h] records agreement on all words of length <= h.
    history: Vec<Vec<Option<usize>>>,
}

impl Quotient {
    fn bits(&self) -> u32 {
        usize::BITS - (self.reps.len() - 1).leading_zeros()
    }

    fn rust(&self, m: &Machine) -> String {
        let mut out = String::from("// Generated by arbiter-synthesis handoff. Do not edit.\n");
        for (name, value) in [
            ("BITS", self.bits() as usize),
            ("CLASSES", self.reps.len()),
            ("START_CODE", self.code[m.start].unwrap()),
        ] {
            writeln!(
                out,
                "#[allow(dead_code)]\npub const {name}: usize = {value};"
            )
            .unwrap();
        }
        for (name, arg) in [("encode", "raw"), ("decode", "code")] {
            writeln!(out,"\n#[allow(dead_code)]\npub fn {name}({arg}: usize) -> Option<usize> {{\n    match {arg} {{").unwrap();
            if name == "encode" {
                for &s in &self.live {
                    writeln!(out, "        {s} => Some({}),", self.code[s].unwrap()).unwrap();
                }
            } else {
                for (c, s) in self.reps.iter().enumerate() {
                    writeln!(out, "        {c} => Some({s}),").unwrap();
                }
            }
            out.push_str("        _ => None,\n    }\n}\n");
        }
        for (name, arg, source) in [
            ("step", "raw", &self.live),
            ("step_code", "code", &self.reps),
        ] {
            writeln!(out,"\n#[allow(dead_code)]\npub fn {name}({arg}: usize, command: usize) -> Option<(usize, usize)> {{\n    match ({arg}, command) {{").unwrap();
            for (i, &s) in source.iter().enumerate() {
                for (a, e) in m.rows[s].iter().enumerate() {
                    let (from, to) = if name == "step" {
                        (s, e.next)
                    } else {
                        (i, self.code[e.next].unwrap())
                    };
                    writeln!(out, "        ({from}, {a}) => Some(({to}, {})),", e.reply).unwrap();
                }
            }
            out.push_str("        _ => None,\n    }\n}\n");
        }
        out
    }

    fn witness(&self, m: &Machine, mut x: usize, mut y: usize) -> Vec<usize> {
        assert!(self.code[x].is_some() && self.code[y].is_some());
        let mut h = self
            .history
            .iter()
            .position(|c| c[x] != c[y])
            .expect("distinct classes");
        let mut word = Vec::new();
        while h > 0 {
            let prev = &self.history[h - 1];
            let a = (0..m.rows[x].len())
                .find(|&a| {
                    let (u, v) = (m.rows[x][a], m.rows[y][a]);
                    u.reply != v.reply || prev[u.next] != prev[v.next]
                })
                .expect("refinement explains split");
            word.push(a);
            let (u, v) = (m.rows[x][a], m.rows[y][a]);
            assert_eq!(u.reply != v.reply, h == 1);
            (x, y) = (u.next, v.next);
            h -= 1;
        }
        word
    }

    fn report(&self, m: &Machine) -> String {
        let mut out = format!(
            "states {} commands {} start {}\nreachable {} classes {} bits {} start_code {}\n",
            m.rows.len(),
            m.rows[0].len(),
            m.start,
            self.live.len(),
            self.reps.len(),
            self.bits(),
            self.code[m.start].unwrap()
        );
        for (s, c) in self.code.iter().enumerate() {
            match c {
                Some(k) => writeln!(out, "raw {s} code {k} representative {}", self.reps[*k]),
                None => writeln!(out, "raw {s} unreachable"),
            }
            .unwrap();
        }
        for (c, &s) in self.reps.iter().enumerate() {
            write!(out, "class {c}").unwrap();
            for e in &m.rows[s] {
                write!(out, " {}/{}", self.code[e.next].unwrap(), e.reply).unwrap();
            }
            out.push('\n');
        }
        for a in 0..self.reps.len() {
            for b in a + 1..self.reps.len() {
                write!(out, "witness {a} {b}").unwrap();
                for i in self.witness(m, self.reps[a], self.reps[b]) {
                    write!(out, " {i}").unwrap();
                }
                out.push('\n');
            }
        }
        out
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().collect();
    let usage = "usage: handoff (report|emit) INPUT.mealy | handoff verify INPUT.mealy REPORT.txt";
    let mode = match (args.get(1).and_then(|s| s.to_str()), args.len()) {
        (Some(m @ ("report" | "emit")), 3) | (Some(m @ "verify"), 4) => m,
        _ => return Err(usage.into()),
    };
    let text = std::fs::read_to_string(&args[2]).map_err(|e| e.to_string())?;
    let m = Machine::parse(&text)?;
    let out = if mode == "verify" {
        let cert = std::fs::read_to_string(&args[3]).map_err(|e| e.to_string())?;
        let pairs = verify::check(&m, &cert)?;
        format!("verified all reachable transitions and {pairs} class pairs\n")
    } else {
        let report = mode == "report";
        let q = m.minimize(report);
        if report {
            q.report(&m)
        } else {
            q.rust(&m)
        }
    };
    std::io::stdout()
        .lock()
        .write_all(out.as_bytes())
        .map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("handoff: {e}");
        std::process::exit(2);
    }
}
