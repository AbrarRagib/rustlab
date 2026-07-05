//! CHAPTER 04 — COLLECTIONS
//! Run me: `cargo run --example 04_collections`
//!
//! The workhorses: Vec, String, HashMap, HashSet, VecDeque, BTreeMap.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn main() {
    // ---- Vec<T>: growable array (your default collection) ----------------
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    let mut v2 = vec![10, 20, 30]; // handy macro
    v2.pop();                      // removes & returns Some(30)

    // Safe vs panicking access:
    println!("v2[0] = {}", v2[0]);              // panics if out of bounds
    println!("v2.get(99) = {:?}", v2.get(99));  // returns Option — safe

    for x in &mut v2 { *x *= 2; }               // mutate in place
    println!("v = {v:?}, v2 = {v2:?}");

    // ---- String: UTF-8, growable ------------------------------------------
    let mut s = String::from("नमस्ते");   // any Unicode, always valid UTF-8
    s.push_str(" world");
    // Strings can't be indexed by integer (bytes ≠ chars!). Iterate instead:
    println!("chars: {:?}", s.chars().take(6).collect::<String>());
    println!("byte len = {}, char count = {}", s.len(), s.chars().count());
    let joined = format!("{}-{}", "2026", "07"); // like println! but returns String
    println!("{joined}");

    // ---- HashMap<K, V>: key-value store ---------------------------------
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert("Blue".to_string(), 10);
    scores.insert("Red".to_string(), 50);

    // The entry API — the idiomatic "insert or update":
    *scores.entry("Blue".to_string()).or_insert(0) += 5;
    scores.entry("Green".to_string()).or_insert(1);
    println!("Blue = {:?}", scores.get("Blue"));

    // Classic use: word frequency counter.
    let text = "the quick the lazy the end";
    let mut freq: HashMap<&str, i32> = HashMap::new();
    for word in text.split_whitespace() {
        *freq.entry(word).or_insert(0) += 1;
    }
    println!("'the' appears {} times", freq["the"]);

    // ---- HashSet<T>: unique values, O(1) membership ------------------------
    let unique: HashSet<i32> = [1, 2, 2, 3, 3, 3].into_iter().collect();
    println!("unique = {unique:?}, contains 2? {}", unique.contains(&2));

    // ---- VecDeque<T>: double-ended queue (perfect for BFS!) -----------------
    let mut dq: VecDeque<i32> = VecDeque::new();
    dq.push_back(1);
    dq.push_back(2);
    dq.push_front(0);
    println!("front = {:?}, back = {:?}", dq.front(), dq.back());

    // ---- BTreeMap<K, V>: sorted map, O(log n), ordered iteration -------------
    let mut sorted: BTreeMap<i32, &str> = BTreeMap::new();
    sorted.insert(3, "three");
    sorted.insert(1, "one");
    sorted.insert(2, "two");
    for (k, val) in &sorted { print!("{k}:{val} "); } // always in key order
    println!();
}
