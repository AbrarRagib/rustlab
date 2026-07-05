//! BINARY MIN-HEAP — built from scratch on a Vec.
//! Parent at i, children at 2i+1 and 2i+2. Push/pop in O(log n), peek O(1).
//! (std provides BinaryHeap, a MAX-heap; building a min-heap teaches the guts.)

#[derive(Debug, Default)]
pub struct MinHeap<T: Ord> {
    data: Vec<T>,
}

impl<T: Ord> MinHeap<T> {
    pub fn new() -> Self {
        MinHeap { data: Vec::new() }
    }

    pub fn push(&mut self, value: T) {
        self.data.push(value);
        self.sift_up(self.data.len() - 1);
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.data.is_empty() { return None; }
        let last = self.data.len() - 1;
        self.data.swap(0, last);      // move min to the end...
        let min = self.data.pop();    // ...remove it in O(1)...
        if !self.data.is_empty() {
            self.sift_down(0);        // ...then restore the heap property.
        }
        min
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    /// Bubble a node up while it's smaller than its parent.
    fn sift_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = (i - 1) / 2;
            if self.data[i] < self.data[parent] {
                self.data.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    /// Push a node down while it's larger than its smallest child.
    fn sift_down(&mut self, mut i: usize) {
        let n = self.data.len();
        loop {
            let (l, r) = (2 * i + 1, 2 * i + 2);
            let mut smallest = i;
            if l < n && self.data[l] < self.data[smallest] { smallest = l; }
            if r < n && self.data[r] < self.data[smallest] { smallest = r; }
            if smallest == i { break; }
            self.data.swap(i, smallest);
            i = smallest;
        }
    }

    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }

    /// Bonus: heapify a whole Vec in O(n) — faster than n pushes.
    pub fn from_vec(data: Vec<T>) -> Self {
        let mut heap = MinHeap { data };
        if heap.data.len() > 1 {
            for i in (0..heap.data.len() / 2).rev() {
                heap.sift_down(i);
            }
        }
        heap
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pops_in_ascending_order() {
        let mut h = MinHeap::new();
        for x in [5, 1, 9, 3, 7, 2, 8] { h.push(x); }
        let mut sorted = Vec::new();
        while let Some(x) = h.pop() { sorted.push(x); }
        assert_eq!(sorted, vec![1, 2, 3, 5, 7, 8, 9]); // heapsort!
    }

    #[test]
    fn peek_shows_min() {
        let mut h = MinHeap::new();
        h.push(10); h.push(4); h.push(15);
        assert_eq!(h.peek(), Some(&4));
        assert_eq!(h.len(), 3); // peek doesn't remove
    }

    #[test]
    fn heapify_from_vec() {
        let h = MinHeap::from_vec(vec![9, 4, 7, 1, 2]);
        assert_eq!(h.peek(), Some(&1));
    }
}
