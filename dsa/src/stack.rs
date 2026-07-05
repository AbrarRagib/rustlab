//! STACK — LIFO (Last In, First Out). Push/pop in O(1).
//! Includes the classic interview favorite: MinStack (O(1) minimum).

/// A generic stack backed by Vec (this is also how you'd do it in production).
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Returns None when empty — no panics, no exceptions.
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

/// MinStack: also returns the current minimum in O(1).
/// Trick: a second stack tracks "minimum so far" in lockstep.
#[derive(Debug, Default)]
pub struct MinStack {
    items: Vec<i64>,
    mins: Vec<i64>,
}

impl MinStack {
    pub fn new() -> Self { Self::default() }

    pub fn push(&mut self, x: i64) {
        let new_min = self.mins.last().map_or(x, |&m| m.min(x));
        self.items.push(x);
        self.mins.push(new_min);
    }

    pub fn pop(&mut self) -> Option<i64> {
        self.mins.pop();
        self.items.pop()
    }

    pub fn min(&self) -> Option<i64> {
        self.mins.last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_lifo_order() {
        let mut s = Stack::new();
        s.push(1); s.push(2); s.push(3);
        assert_eq!(s.peek(), Some(&3));
        assert_eq!(s.pop(), Some(3));
        assert_eq!(s.pop(), Some(2));
        assert_eq!(s.pop(), Some(1));
        assert_eq!(s.pop(), None);
        assert!(s.is_empty());
    }

    #[test]
    fn min_stack_tracks_min() {
        let mut s = MinStack::new();
        s.push(5); s.push(2); s.push(8); s.push(1);
        assert_eq!(s.min(), Some(1));
        s.pop(); // remove 1
        assert_eq!(s.min(), Some(2));
        s.pop(); s.pop(); // remove 8, 2
        assert_eq!(s.min(), Some(5));
    }
}
