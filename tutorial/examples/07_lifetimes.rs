//! CHAPTER 07 — LIFETIMES
//! Run me: `cargo run --example 07_lifetimes`
//!
//! A lifetime is the region of code where a reference is valid.
//! Lifetime ANNOTATIONS ('a) don't change how long anything lives —
//! they DESCRIBE relationships so the compiler can verify safety.

// ❌ This would NOT compile — which input does the output borrow from?
// fn longest(x: &str, y: &str) -> &str { ... }

// ✅ 'a says: "the returned reference lives no longer than the SHORTER
//    of the two inputs". Now the compiler can check every call site.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Structs holding references need lifetimes too:
// "an Excerpt cannot outlive the text it points into."
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn announce(&self, note: &str) -> &'a str {
        println!("note: {note}");
        self.part
    }
}

// ---- Elision: why you usually DON'T write lifetimes ------------------------
// These two signatures are identical; the compiler infers the second:
//   fn first_word<'a>(s: &'a str) -> &'a str
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

// 'static = lives for the entire program (e.g. string literals).
fn motto() -> &'static str {
    "fearless memory safety"
}

fn main() {
    let s1 = String::from("long string is long");
    {
        let s2 = String::from("short");
        // result's lifetime = the shorter one (s2's) — fine, we use it here:
        let result = longest(s1.as_str(), s2.as_str());
        println!("longest = {result}");
    }
    // Using `result` out here would be a compile error. The borrow checker
    // just prevented a use-after-free — at compile time, for free.

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let e = Excerpt { part: first_sentence };
    println!("excerpt: {}", e.announce("found one"));

    println!("first word: {}", first_word(&novel));
    println!("motto: {}", motto());
}
