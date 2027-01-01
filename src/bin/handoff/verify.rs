//! Validate a certificate without invoking the minimizer or its witness search.
//! Check the supplied partition by forward simulation. Check pair distances
//! by the shortest-path equations, including first-command tie breaking.

use super::{number, Machine};
use std::collections::BTreeMap;

pub(super) fn check(m: &Machine, certificate: &str) -> Result<usize, String> {
    let (n, k) = (m.rows.len(), m.rows[0].len());
    let mut lines = certificate.lines();
    if lines.next() != Some(format!("states {n} commands {k} start {}", m.start).as_str()) {
        return Err("incorrect table header".into());
    }
    let summary: Vec<_> = lines
        .next()
        .ok_or("missing summary")?
        .split_whitespace()
        .collect();
    let ["reachable", live, "classes", classes, "bits", bits, "start_code", initial] =
        summary.as_slice()
    else {
        return Err("invalid summary".into());
    };
    let (live, classes, bits, initial) = (
        number(live)?,
        number(classes)?,
        number(bits)?,
        number(initial)?,
    );
    let mut seen = vec![false; n];
    let mut stack = vec![m.start];
    while let Some(x) = stack.pop() {
        if !seen[x] {
            seen[x] = true;
            stack.extend(m.rows[x].iter().map(|e| e.next));
        }
    }
    if live != seen.iter().filter(|s| **s).count()
        || classes == 0
        || classes > live
        || bits > 32
        || (1u64 << bits) < classes as u64
        || (bits > 0 && (1u64 << (bits - 1)) >= classes as u64)
    {
        return Err("incorrect reachable count, class count or width".into());
    }
    let mut codes = vec![None; n];
    let mut reps = Vec::new();
    for s in 0..n {
        let row = lines.next().ok_or("missing raw row")?;
        if !seen[s] {
            if row != format!("raw {s} unreachable") {
                return Err(format!("raw {s} is unreachable"));
            }
            continue;
        }
        let f: Vec<_> = row.split_whitespace().collect();
        let ["raw", state, "code", c, "representative", r] = f.as_slice() else {
            return Err(format!("invalid raw row {s}"));
        };
        let c = number(c)?;
        if c == reps.len() {
            reps.push(s);
        }
        if number(state)? != s || reps.get(c) != Some(&number(r)?) {
            return Err(format!("invalid code or representative for raw {s}"));
        }
        codes[s] = Some(c);
    }
    if codes[m.start] != Some(initial) || reps.len() != classes {
        return Err("incorrect initial code or class count".into());
    }

    // The representative specifies the common transition of its class.
    for (s, code) in codes.iter().enumerate() {
        if let Some(c) = code {
            for (e, f) in m.rows[s].iter().zip(&m.rows[reps[*c]]) {
                if e.reply != f.reply || codes[e.next] != codes[f.next] {
                    return Err(format!("class {c} disagrees at raw {s}"));
                }
            }
        }
    }
    let mut quotient = Vec::new();
    for (c, &r) in reps.iter().enumerate() {
        let mut row = format!("class {c}");
        let mut edges = Vec::new();
        for e in &m.rows[r] {
            let target = codes[e.next].ok_or("missing successor code")?;
            row.push_str(&format!(" {target}/{}", e.reply));
            edges.push((target, e.reply));
        }
        if lines.next() != Some(row.as_str()) {
            return Err(format!("incorrect class row {c}"));
        }
        quotient.push(edges);
    }
    let mut words = BTreeMap::new();
    for x in 0..classes {
        for y in x + 1..classes {
            let row = lines.next().ok_or("missing witness")?;
            let prefix = format!("witness {x} {y} ");
            let body = row
                .strip_prefix(&prefix)
                .ok_or_else(|| format!("expected witness for {x} {y}"))?;
            let word = body
                .split_whitespace()
                .map(number)
                .collect::<Result<Vec<_>, _>>()?;
            if word.is_empty() || word.len() >= classes || word.iter().any(|&a| a >= k) {
                return Err(format!("invalid witness for {x} {y}"));
            }
            words.insert((x, y), word);
        }
    }
    if lines.next().is_some() {
        return Err("trailing data".into());
    }

    for (&(x, y), word) in &words {
        let mut best = None;
        for a in 0..k {
            let ((u, o), (v, p)) = (quotient[x][a], quotient[y][a]);
            let suffix: &[usize] = if o != p {
                &[]
            } else if u == v {
                continue;
            } else {
                &words[&(u.min(v), u.max(v))]
            };
            // Commands are visited in numeric order. Keep the first shortest.
            if best.is_none_or(|(_, old): (usize, &[usize])| suffix.len() < old.len()) {
                best = Some((a, suffix));
            }
        }
        if best != Some((word[0], &word[1..])) {
            return Err(format!(
                "witness for {x} {y} violates the shortest-path equations"
            ));
        }
    }
    Ok(words.len())
}
