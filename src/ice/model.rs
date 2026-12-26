use super::*;
use std::collections::{HashSet, VecDeque};
// Three accepted jobs. Zero is idle, jobs use 1..=3. Each tick is one ms.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
struct State {
    attempt: [u8; 3],
    terminal: [bool; 3],
    owner: [usize; 2],
    remaining: [u8; 2],
    failures: u8,
}
pub fn explore() -> Result<V> {
    let root = State::default();
    let mut seen = HashSet::from([root]);
    let mut q = VecDeque::from([(root, 0)]);
    let (mut edges, mut depth) = (0, 0);
    while let Some((s, level)) = q.pop_front() {
        depth = depth.max(level);
        if s.terminal.iter().all(|x| *x) {
            continue;
        }
        let mut ready = s;
        for d in 0..2 {
            if ready.owner[d] == 0
                && let Some(j) =
                    (1..=3).find(|j| !ready.terminal[j - 1] && !ready.owner.contains(j))
            {
                ready.owner[d] = j;
                ready.attempt[j - 1] += 1;
                ready.remaining[d] = if j == 1 { 2 } else { 1 };
            }
        }
        ensure!(
            ready.owner != [0, 0] && (ready.owner[0] == 0 || ready.owner[0] != ready.owner[1]),
            "stuck/double {s:?}"
        );
        for failed in 0..=2 {
            if failed < 2 && (s.failures == 2 || ready.owner[failed] == 0) {
                continue;
            }
            let mut next = ready;
            for d in 0..2 {
                let id = ready.owner[d];
                if id == 0 {
                    continue;
                }
                ensure!(
                    !s.terminal[id - 1] && ready.attempt[id - 1] <= 2,
                    "terminal reused {s:?}"
                );
                next.remaining[d] -= 1;
                if failed == d || next.remaining[d] == 0 {
                    next.owner[d] = 0;
                    next.remaining[d] = 0;
                    if failed == d {
                        next.failures += 1
                    }
                    next.terminal[id - 1] = failed != d || next.attempt[id - 1] == 2;
                }
            }
            edges += 1;
            if seen.insert(next) {
                q.push_back((next, level + 1))
            }
        }
    }
    Ok(
        json!({"states":seen.len(),"transitions":edges,"max_bfs_depth":depth,"exhaustive":true,"counterexamples":[],"bounds":{"jobs":3,"drones":2,"durations_ms":[2,1,1],"attempts":2,"failures":2,"recovery":"next tick"}}),
    )
}
