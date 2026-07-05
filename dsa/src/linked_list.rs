//! SINGLY LINKED LIST — the famous "hard in Rust" structure.
//! Ownership makes you think: each node OWNS the next via Box.
//! (This is a rite of passage; see the book "Too Many Linked Lists".)

#[derive(Debug)]
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>, // Box = heap allocation, enables recursion
}

#[derive(Debug, Default)]
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList { head: None, len: 0 }
    }

    /// O(1). `take()` swaps the old head out, avoiding ownership fights.
    pub fn push_front(&mut self, value: T) {
        let new = Box::new(Node { value, next: self.head.take() });
        self.head = Some(new);
        self.len += 1;
    }

    /// O(1).
    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            self.len -= 1;
            node.value
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.value)
    }

    /// THE interview classic — iterative reversal in O(n), O(1) extra space.
    pub fn reverse(&mut self) {
        let mut prev: Option<Box<Node<T>>> = None;
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take(); // detach the rest
            node.next = prev;           // point backwards
            prev = Some(node);          // advance
        }
        self.head = prev;
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter { next: self.head.as_deref() }
    }
}

/// A borrowing iterator — lets `for x in list.iter()` work.
pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.value
        })
    }
}

// Without this, dropping a very long list recurses and can blow the stack.
impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take(); // iterative drop
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_peek() {
        let mut list = LinkedList::new();
        list.push_front(3);
        list.push_front(2);
        list.push_front(1);
        assert_eq!(list.len(), 3);
        assert_eq!(list.peek(), Some(&1));
        assert_eq!(list.pop_front(), Some(1));
        assert_eq!(list.pop_front(), Some(2));
        assert_eq!(list.pop_front(), Some(3));
        assert_eq!(list.pop_front(), None);
    }

    #[test]
    fn reverse_works() {
        let mut list = LinkedList::new();
        for x in [3, 2, 1] { list.push_front(x); } // list = 1 -> 2 -> 3
        list.reverse();                            // list = 3 -> 2 -> 1
        let collected: Vec<i32> = list.iter().copied().collect();
        assert_eq!(collected, vec![3, 2, 1]);
    }

    #[test]
    fn long_list_drops_without_stack_overflow() {
        let mut list = LinkedList::new();
        for i in 0..200_000 { list.push_front(i); }
        drop(list); // would overflow with naive recursive Drop
    }
}
