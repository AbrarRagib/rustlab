//! CHAPTER 11 — DECLARATIVE MACROS (macro_rules!)
//! Run me: `cargo run --example 11_macros`
//!
//! Macros generate code at compile time. `println!`, `vec!`, `format!` —
//! you've been using them all along. Here's how to write your own.

// ---- Simplest macro: no arguments -----------------------------------------
macro_rules! say_hello {
    () => {
        println!("Hello from a macro!");
    };
}

// ---- Matching arguments -------------------------------------------------------
// $name:expr captures an expression. Other fragment types: ident, ty,
// pat, block, literal, tt (token tree) ...
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

// ---- Multiple rules (like match arms for syntax) ---------------------------------
macro_rules! min_of {
    ($a:expr) => { $a };
    // Recursion! min_of!(a, b, c) => a.min(min_of!(b, c))
    ($a:expr, $($rest:expr),+) => {
        std::cmp::min($a, min_of!($($rest),+))
    };
}

// ---- Repetition: how vec! works ----------------------------------------------------
// $( ... ),* = "zero or more, separated by commas"
macro_rules! my_vec {
    ($($item:expr),* $(,)?) => {{   // $(,)? allows an optional trailing comma
        let mut v = Vec::new();
        $( v.push($item); )*        // the body repeats once per capture
        v
    }};
}

// ---- A genuinely useful one: build a HashMap literal --------------------------------
macro_rules! hashmap {
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut m = std::collections::HashMap::new();
        $( m.insert($key, $val); )*
        m
    }};
}

// ---- Generate boilerplate: define many similar structs at once ------------------------
macro_rules! make_unit {
    ($($name:ident),*) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
            struct $name(f64);
        )*
    };
}
make_unit!(Kilometers, Miles, Lightyears);

fn main() {
    say_hello!();
    println!("square!(7) = {}", square!(7));
    println!("min_of!(5, 2, 9, 1, 7) = {}", min_of!(5, 2, 9, 1, 7));

    let v = my_vec![10, 20, 30,];
    println!("my_vec! = {v:?}");

    let capitals = hashmap!{
        "France" => "Paris",
        "Japan" => "Tokyo",
        "Bangladesh" => "Dhaka",
    };
    println!("capital of Japan = {}", capitals["Japan"]);

    let d = Kilometers(42.0);
    let m = Miles(26.2);
    let ly = Lightyears(4.2);
    println!("{d:?} {m:?} {ly:?} — three structs from one macro line");

    // NOTE: there are also *procedural* macros (#[derive(...)], attribute
    // macros) — they live in separate crates and manipulate token streams.
    // That's the next frontier once you're comfortable with macro_rules!.
}
