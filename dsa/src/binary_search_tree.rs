//! BINARY SEARCH TREE — left < node < right.
//! Average O(log n) insert/search; worst case O(n) if unbalanced.
//! (Balanced trees — AVL/Red-Black — are the natural next step; std's
//! BTreeMap is what you'd use in production.)

#[derive(Debug)]
struct Node<T: Ord> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

#[derive(Debug, Default)]
pub struct Bst<T: Ord> {
    root: Option<Box<Node<T>>>,
    size: usize,
}

impl<T: Ord> Bst<T> {
    pub fn new() -> Self {
        Bst { root: None, size: 0 }
    }

    /// Returns false if the value was already present (no duplicates).
    pub fn insert(&mut self, value: T) -> bool {
        // Walk down a &mut Option<Box<Node>> until we find an empty slot.
        let mut cursor = &mut self.root;
        while let Some(node) = cursor {
            cursor = match value.cmp(&node.value) {
                std::cmp::Ordering::Less => &mut node.left,
                std::cmp::Ordering::Greater => &mut node.right,
                std::cmp::Ordering::Equal => return false,
            };
        }
        *cursor = Some(Box::new(Node { value, left: None, right: None }));
        self.size += 1;
        true
    }

    pub fn contains(&self, value: &T) -> bool {
        let mut cursor = &self.root;
        while let Some(node) = cursor {
            cursor = match value.cmp(&node.value) {
                std::cmp::Ordering::Less => &node.left,
                std::cmp::Ordering::Greater => &node.right,
                std::cmp::Ordering::Equal => return true,
            };
        }
        false
    }

    pub fn min(&self) -> Option<&T> {
        let mut cursor = self.root.as_deref()?;
        while let Some(left) = cursor.left.as_deref() {
            cursor = left;
        }
        Some(&cursor.value)
    }

    /// In-order traversal visits values in SORTED order — the defining
    /// property of a BST.
    pub fn in_order(&self) -> Vec<&T> {
        let mut out = Vec::with_capacity(self.size);
        fn walk<'a, T: Ord>(node: &'a Option<Box<Node<T>>>, out: &mut Vec<&'a T>) {
            if let Some(n) = node {
                walk(&n.left, out);
                out.push(&n.value);
                walk(&n.right, out);
            }
        }
        walk(&self.root, &mut out);
        out
    }

    pub fn height(&self) -> usize {
        fn h<T: Ord>(node: &Option<Box<Node<T>>>) -> usize {
            node.as_ref().map_or(0, |n| 1 + h(&n.left).max(h(&n.right)))
        }
        h(&self.root)
    }

    pub fn len(&self) -> usize { self.size }
    pub fn is_empty(&self) -> bool { self.size == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_contains() {
        let mut t = Bst::new();
        for x in [50, 30, 70, 20, 40, 60, 80] { assert!(t.insert(x)); }
        assert!(!t.insert(50)); // duplicate rejected
        assert!(t.contains(&40));
        assert!(!t.contains(&99));
        assert_eq!(t.len(), 7);
        assert_eq!(t.min(), Some(&20));
    }

    #[test]
    fn in_order_is_sorted() {
        let mut t = Bst::new();
        for x in [5, 3, 8, 1, 4, 7, 9] { t.insert(x); }
        let vals: Vec<i32> = t.in_order().into_iter().copied().collect();
        assert_eq!(vals, vec![1, 3, 4, 5, 7, 8, 9]);
    }

    #[test]
    fn height_of_balanced_input() {
        let mut t = Bst::new();
        for x in [4, 2, 6, 1, 3, 5, 7] { t.insert(x); }
        assert_eq!(t.height(), 3);
    }
}
