//! UNION-FIND (Disjoint Set Union) — with path compression + union by rank.
//! Near-O(1) amortized ops (inverse Ackermann). Powers Kruskal's MST,
//! dynamic connectivity, "number of islands II", account merging...

#[derive(Debug)]
pub struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
    components: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        UnionFind {
            parent: (0..n).collect(), // everyone starts as their own root
            rank: vec![0; n],
            components: n,
        }
    }

    /// Find the root, flattening the path as we go (path compression).
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]); // point straight at root
        }
        self.parent[x]
    }

    /// Merge the sets containing a and b. Returns false if already merged.
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }
        // Union by rank: attach the shorter tree under the taller one.
        match self.rank[ra].cmp(&self.rank[rb]) {
            std::cmp::Ordering::Less => self.parent[ra] = rb,
            std::cmp::Ordering::Greater => self.parent[rb] = ra,
            std::cmp::Ordering::Equal => {
                self.parent[rb] = ra;
                self.rank[ra] += 1;
            }
        }
        self.components -= 1;
        true
    }

    pub fn connected(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    pub fn component_count(&self) -> usize {
        self.components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_and_connectivity() {
        let mut uf = UnionFind::new(6);
        assert_eq!(uf.component_count(), 6);
        assert!(uf.union(0, 1));
        assert!(uf.union(1, 2));
        assert!(!uf.union(0, 2)); // already connected
        assert!(uf.connected(0, 2));
        assert!(!uf.connected(0, 5));
        assert_eq!(uf.component_count(), 4); // {0,1,2} {3} {4} {5}
    }
}
