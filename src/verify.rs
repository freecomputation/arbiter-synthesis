//! Check every reachable pair of controller state and last contested grant.
//! The monitor is an offline proof tool. The deployed table cannot read it.
use crate::{
    model::{Grant, Request},
    synthesis::Table,
};

const PAIRS: usize = 2 * 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Violation {
    InvalidGrant,
    RepeatedWinner,
}

/// Shortest rejecting input, starting in controller state zero.
#[derive(Debug, PartialEq, Eq)]
pub struct Witness {
    pub violation: Violation,
    path: [Request; PAIRS],
    len: usize,
}

impl Witness {
    pub fn inputs(&self) -> &[Request] {
        &self.path[..self.len]
    }
}

#[derive(Clone, Copy)]
struct Node {
    state: u8,
    last: Grant,
    path: [Request; PAIRS],
    depth: usize,
}

pub fn check(table: &Table) -> Result<(), Witness> {
    let mut queue = [Node {
        state: 0,
        last: Grant::None,
        path: [Request::Idle; PAIRS],
        depth: 0,
    }; PAIRS];
    let mut seen = [false; PAIRS];
    seen[0] = true;
    let (mut head, mut tail) = (0, 1);
    while head < tail {
        let node = queue[head];
        head += 1;
        for request in Request::ALL {
            let edge = table.edge(node.state, request).expect("closed table");
            let mut path = node.path;
            path[node.depth] = request;
            let depth = node.depth + 1;
            let last = if request == Request::Both {
                edge.grant
            } else {
                node.last
            };
            let violation = if !request.permits(edge.grant) {
                Some(Violation::InvalidGrant)
            } else if request == Request::Both && node.last == edge.grant {
                Some(Violation::RepeatedWinner)
            } else {
                None
            };
            if let Some(violation) = violation {
                return Err(Witness {
                    violation,
                    path,
                    len: depth,
                });
            }
            // Every pair enters the queue at most once. Any shortest
            // rejecting trace visits at most PAIRS nodes before failure.
            let index = 3 * edge.next as usize + last as usize;
            if !seen[index] {
                seen[index] = true;
                queue[tail] = Node {
                    state: edge.next,
                    last,
                    path,
                    depth,
                };
                tail += 1;
            }
        }
    }
    Ok(())
}
