//! GRAPH ALGORITHMS — Dijkstra, topological sort, cycle detection.
//! (BFS/DFS traversals live in the `dsa::graph` module.)

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Dijkstra's shortest path (non-negative weights) — O((V+E) log V).
/// `adj[u]` = list of (neighbor, weight). Returns dist from `start`
/// to every node; None = unreachable.
pub fn dijkstra(adj: &[Vec<(usize, u64)>], start: usize) -> Vec<Option<u64>> {
    let mut dist: Vec<Option<u64>> = vec![None; adj.len()];
    // BinaryHeap is a MAX-heap; Reverse(...) flips it into a min-heap.
    let mut heap = BinaryHeap::new();
    dist[start] = Some(0);
    heap.push(Reverse((0u64, start)));

    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u] != Some(d) { continue; } // stale entry — skip ("lazy deletion")
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if dist[v].map_or(true, |cur| nd < cur) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

/// Topological sort via Kahn's algorithm (BFS on in-degrees).
/// Returns None if the graph has a cycle — which makes this double
/// as a cycle detector for directed graphs.
pub fn topological_sort(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    let mut in_degree = vec![0usize; n];
    for edges in adj {
        for &v in edges { in_degree[v] += 1; }
    }
    // Start with all nodes that nothing depends on.
    let mut queue: std::collections::VecDeque<usize> =
        (0..n).filter(|&u| in_degree[u] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            in_degree[v] -= 1;
            if in_degree[v] == 0 { queue.push_back(v); }
        }
    }
    (order.len() == n).then_some(order) // fewer than n => cycle
}

/// "Course Schedule": can all courses be finished given prerequisites?
pub fn can_finish(num_courses: usize, prerequisites: &[(usize, usize)]) -> bool {
    let mut adj = vec![Vec::new(); num_courses];
    for &(course, prereq) in prerequisites {
        adj[prereq].push(course);
    }
    topological_sort(&adj).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dijkstra_small_graph() {
        // 0 --1--> 1 --2--> 2,   0 --4--> 2,   3 unreachable
        let adj = vec![
            vec![(1, 1), (2, 4)],
            vec![(2, 2)],
            vec![],
            vec![],
        ];
        let dist = dijkstra(&adj, 0);
        assert_eq!(dist, vec![Some(0), Some(1), Some(3), None]);
    }

    #[test]
    fn topo_sort_dag() {
        // 5->2, 5->0, 4->0, 4->1, 2->3, 3->1
        let adj = vec![
            vec![],        // 0
            vec![],        // 1
            vec![3],       // 2
            vec![1],       // 3
            vec![0, 1],    // 4
            vec![2, 0],    // 5
        ];
        let order = topological_sort(&adj).expect("DAG must sort");
        // verify: every edge (u -> v) has u before v
        let pos: Vec<usize> = {
            let mut p = vec![0; 6];
            for (i, &node) in order.iter().enumerate() { p[node] = i; }
            p
        };
        for (u, edges) in adj.iter().enumerate() {
            for &v in edges { assert!(pos[u] < pos[v]); }
        }
    }

    #[test]
    fn cycle_detected() {
        let adj = vec![vec![1], vec![2], vec![0]]; // 0->1->2->0
        assert!(topological_sort(&adj).is_none());
    }

    #[test]
    fn course_schedule() {
        assert!(can_finish(2, &[(1, 0)]));          // take 0, then 1
        assert!(!can_finish(2, &[(1, 0), (0, 1)])); // circular prereqs
    }
}
