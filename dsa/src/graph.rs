//! GRAPH — adjacency-list representation with BFS & DFS traversals.
//! Nodes are usize indices; a HashMap-keyed version is a good exercise.

use std::collections::VecDeque;

#[derive(Debug)]
pub struct Graph {
    pub adj: Vec<Vec<usize>>,
    directed: bool,
}

impl Graph {
    pub fn new(nodes: usize, directed: bool) -> Self {
        Graph { adj: vec![Vec::new(); nodes], directed }
    }

    pub fn add_edge(&mut self, u: usize, v: usize) {
        self.adj[u].push(v);
        if !self.directed {
            self.adj[v].push(u);
        }
    }

    /// Breadth-First Search: explores level by level using a QUEUE.
    /// Returns visit order. Finds shortest paths in unweighted graphs.
    pub fn bfs(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.adj.len()];
        let mut order = Vec::new();
        let mut queue = VecDeque::new();
        visited[start] = true;
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for &v in &self.adj[u] {
                if !visited[v] {
                    visited[v] = true; // mark when ENQUEUED, not dequeued
                    queue.push_back(v);
                }
            }
        }
        order
    }

    /// Depth-First Search: dives deep using a STACK (here: iterative).
    pub fn dfs(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.adj.len()];
        let mut order = Vec::new();
        let mut stack = vec![start];
        while let Some(u) = stack.pop() {
            if visited[u] { continue; }
            visited[u] = true;
            order.push(u);
            // Push in reverse so lower-numbered neighbors are visited first.
            for &v in self.adj[u].iter().rev() {
                if !visited[v] { stack.push(v); }
            }
        }
        order
    }

    /// Shortest path (edge count) from `start` to every node; None = unreachable.
    pub fn shortest_distances(&self, start: usize) -> Vec<Option<usize>> {
        let mut dist = vec![None; self.adj.len()];
        let mut queue = VecDeque::new();
        dist[start] = Some(0);
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            for &v in &self.adj[u] {
                if dist[v].is_none() {
                    dist[v] = Some(dist[u].unwrap() + 1);
                    queue.push_back(v);
                }
            }
        }
        dist
    }

    /// Count connected components (undirected graphs).
    pub fn connected_components(&self) -> usize {
        let mut visited = vec![false; self.adj.len()];
        let mut count = 0;
        for start in 0..self.adj.len() {
            if visited[start] {
                continue;
            }
            count += 1;
            let mut stack = vec![start];
            while let Some(u) = stack.pop() {
                if visited[u] { continue; }
                visited[u] = true;
                stack.extend(self.adj[u].iter().copied().filter(|&v| !visited[v]));
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Graph {
        // 0—1, 0—2, 1—3, 2—3, 4 isolated
        let mut g = Graph::new(5, false);
        g.add_edge(0, 1);
        g.add_edge(0, 2);
        g.add_edge(1, 3);
        g.add_edge(2, 3);
        g
    }

    #[test]
    fn bfs_level_order() {
        assert_eq!(sample().bfs(0), vec![0, 1, 2, 3]);
    }

    #[test]
    fn dfs_goes_deep() {
        assert_eq!(sample().dfs(0), vec![0, 1, 3, 2]);
    }

    #[test]
    fn distances() {
        let d = sample().shortest_distances(0);
        assert_eq!(d, vec![Some(0), Some(1), Some(1), Some(2), None]);
    }

    #[test]
    fn components() {
        assert_eq!(sample().connected_components(), 2); // {0,1,2,3} and {4}
    }
}
