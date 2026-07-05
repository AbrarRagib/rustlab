//! QUEUE — FIFO (First In, First Out).
//! Two implementations: VecDeque-backed (practical) and the classic
//! interview question "build a queue from two stacks" (amortized O(1)).

use std::collections::VecDeque;

#[derive(Debug, Default)]
pub struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue { items: VecDeque::new() }
    }

    pub fn enqueue(&mut self, item: T) {
        self.items.push_back(item);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    pub fn front(&self) -> Option<&T> { self.items.front() }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
}

/// Queue built from two stacks.
/// enqueue -> push to `inbox`. dequeue -> pop from `outbox`,
/// refilling it (reversed!) from `inbox` only when empty.
/// Each element moves at most twice => amortized O(1).
#[derive(Debug, Default)]
pub struct TwoStackQueue<T> {
    inbox: Vec<T>,
    outbox: Vec<T>,
}

impl<T> TwoStackQueue<T> {
    pub fn new() -> Self {
        TwoStackQueue { inbox: Vec::new(), outbox: Vec::new() }
    }

    pub fn enqueue(&mut self, item: T) {
        self.inbox.push(item);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        if self.outbox.is_empty() {
            while let Some(x) = self.inbox.pop() {
                self.outbox.push(x); // reversing restores FIFO order
            }
        }
        self.outbox.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_fifo_order() {
        let mut q = Queue::new();
        q.enqueue("a"); q.enqueue("b"); q.enqueue("c");
        assert_eq!(q.dequeue(), Some("a"));
        assert_eq!(q.front(), Some(&"b"));
        assert_eq!(q.len(), 2);
    }

    #[test]
    fn two_stack_queue_interleaved() {
        let mut q = TwoStackQueue::new();
        q.enqueue(1); q.enqueue(2);
        assert_eq!(q.dequeue(), Some(1));
        q.enqueue(3);
        assert_eq!(q.dequeue(), Some(2));
        assert_eq!(q.dequeue(), Some(3));
        assert_eq!(q.dequeue(), None);
    }
}
