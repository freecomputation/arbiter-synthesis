//! Project the archived cap-two arbitration graph onto three observer contracts.
//! Read the decompressed output of arbiter_audit --transitions from stdin.

#![forbid(unsafe_code)]
use std::io::{self, BufRead, BufWriter, Write};

fn main() {
    let mut rows = io::stdin().lock().lines();
    assert_eq!(
        rows.next().unwrap().unwrap(),
        "cap,failure,source,event,reply,target"
    );
    let mut graphs = [Vec::new(), Vec::new()];
    for row in rows {
        let row = row.unwrap();
        if !row.starts_with("2,") {
            continue;
        }
        let fields: Vec<_> = row.split(',').collect();
        let [_, faults, s, a, reply, next] = fields.as_slice() else {
            panic!("invalid transition")
        };
        let graph = &mut graphs[usize::from(faults.parse::<bool>().unwrap())];
        graph.push((
            s.parse::<usize>().unwrap(),
            a.parse::<usize>().unwrap(),
            reply.parse::<i64>().unwrap(),
            next.parse::<usize>().unwrap(),
        ));
    }
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
    for (name, states, k, faults, detail) in [
        ("compact", 152, 17, false, false),
        ("detailed", 152, 17, false, true),
        ("failure", 277, 27, true, true),
    ] {
        let graph = &graphs[usize::from(faults)];
        assert_eq!(graph.len(), states * k);
        let mut out =
            BufWriter::new(std::fs::File::create(dir.join(format!("{name}.mealy"))).unwrap());
        writeln!(out, "mealy {states} {k} 0").unwrap();
        for (index, &(s, a, reply, next)) in graph.iter().enumerate() {
            assert_eq!((s, a), (index / k, index % k));
            assert!(next < states);
            if a == 0 {
                write!(out, "{s}").unwrap();
            }
            // Offset detailed replies by six. Compact outputs are rejection,
            // acceptance, grant to A, grant to B, in that order.
            let observed = if detail {
                u32::try_from(reply + 6).unwrap()
            } else {
                match reply.cmp(&0) {
                    std::cmp::Ordering::Less => 0,
                    std::cmp::Ordering::Equal => 1,
                    std::cmp::Ordering::Greater => 2 + u32::try_from(reply % 2).unwrap(),
                }
            };
            write!(out, " {next}/{observed}").unwrap();
            if a + 1 == k {
                writeln!(out).unwrap();
            }
        }
        out.flush().unwrap();
    }
}
