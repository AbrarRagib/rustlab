//! LRU CACHE — evicts the Least Recently Used entry when full.
//! One of the most-asked system-design/DSA interview questions.
//!
//! Design here: HashMap<K, (V, stamp)> + BTreeMap<stamp, K>.
//! Every access re-stamps the key with a growing counter; the BTreeMap's
//! smallest stamp is always the LRU entry. get/put are O(log n).
//! (The classic O(1) version uses an intrusive doubly-linked list — a great
//! advanced exercise in Rust, usually done with indices or unsafe.)

use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;

#[derive(Debug)]
pub struct LruCache<K: Eq + Hash + Clone, V> {
    capacity: usize,
    map: HashMap<K, (V, u64)>,
    order: BTreeMap<u64, K>, // stamp -> key, oldest stamp first
    clock: u64,
}

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be positive");
        LruCache { capacity, map: HashMap::new(), order: BTreeMap::new(), clock: 0 }
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.clock += 1;
        let clock = self.clock;
        if let Some((_, stamp)) = self.map.get_mut(key) {
            self.order.remove(stamp);        // forget the old position...
            *stamp = clock;
            self.order.insert(clock, key.clone()); // ...move to "most recent"
        }
        self.map.get(key).map(|(v, _)| v)
    }

    pub fn put(&mut self, key: K, value: V) {
        self.clock += 1;
        if let Some((old_v, stamp)) = self.map.get_mut(&key) {
            self.order.remove(stamp); // updating counts as a "use"
            *old_v = value;
            *stamp = self.clock;
            self.order.insert(self.clock, key);
            return;
        }
        if self.map.len() == self.capacity {
            // Evict: smallest stamp = least recently used.
            if let Some((&oldest, _)) = self.order.iter().next() {
                if let Some(victim) = self.order.remove(&oldest) {
                    self.map.remove(&victim);
                }
            }
        }
        self.map.insert(key.clone(), (value, self.clock));
        self.order.insert(self.clock, key);
    }

    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used() {
        let mut cache = LruCache::new(2);
        cache.put("a", 1);
        cache.put("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1)); // "a" is now most recent
        cache.put("c", 3);                     // evicts "b", not "a"
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn update_refreshes_recency() {
        let mut cache = LruCache::new(2);
        cache.put(1, "one");
        cache.put(2, "two");
        cache.put(1, "ONE");   // update = use
        cache.put(3, "three"); // evicts 2
        assert_eq!(cache.get(&2), None);
        assert_eq!(cache.get(&1), Some(&"ONE"));
    }
}
