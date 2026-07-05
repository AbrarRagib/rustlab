//! TRIE (prefix tree) — the autocomplete data structure.
//! insert/search/prefix all run in O(word length), independent of how
//! many words are stored.

use std::collections::HashMap;

#[derive(Debug, Default)]
struct TrieNode {
    children: HashMap<char, TrieNode>,
    is_word: bool,
}

#[derive(Debug, Default)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Trie::default()
    }

    pub fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for ch in word.chars() {
            node = node.children.entry(ch).or_default(); // walk/create path
        }
        node.is_word = true;
    }

    /// Exact-word membership.
    pub fn contains(&self, word: &str) -> bool {
        self.walk(word).map_or(false, |n| n.is_word)
    }

    /// Does ANY stored word start with this prefix?
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.walk(prefix).is_some()
    }

    /// Autocomplete: all words beginning with `prefix`, sorted.
    pub fn words_with_prefix(&self, prefix: &str) -> Vec<String> {
        let mut results = Vec::new();
        if let Some(start) = self.walk(prefix) {
            let mut buf = prefix.to_string();
            collect(start, &mut buf, &mut results);
        }
        results.sort();
        results
    }

    fn walk(&self, s: &str) -> Option<&TrieNode> {
        let mut node = &self.root;
        for ch in s.chars() {
            node = node.children.get(&ch)?;
        }
        Some(node)
    }
}

fn collect(node: &TrieNode, buf: &mut String, out: &mut Vec<String>) {
    if node.is_word {
        out.push(buf.clone());
    }
    for (&ch, child) in &node.children {
        buf.push(ch);
        collect(child, buf, out);
        buf.pop(); // backtrack
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_search() {
        let mut t = Trie::new();
        t.insert("apple");
        assert!(t.contains("apple"));
        assert!(!t.contains("app"));     // prefix, but not a stored word
        assert!(t.starts_with("app"));
        t.insert("app");
        assert!(t.contains("app"));
    }

    #[test]
    fn autocomplete() {
        let mut t = Trie::new();
        for w in ["car", "card", "care", "dog"] { t.insert(w); }
        assert_eq!(t.words_with_prefix("car"), vec!["car", "card", "care"]);
        assert!(t.words_with_prefix("zebra").is_empty());
    }
}
