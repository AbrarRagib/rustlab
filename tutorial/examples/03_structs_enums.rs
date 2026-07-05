//! CHAPTER 03 — STRUCTS, ENUMS & PATTERN MATCHING
//! Run me: `cargo run --example 03_structs_enums`
//!
//! Structs group data. Enums model "one of several shapes".
//! `match` + enums = Rust's most beloved combo.

#[derive(Debug)] // auto-generate debug printing with {:?}
struct Rectangle {
    width: f64,
    height: f64,
}

// Behavior lives in `impl` blocks.
impl Rectangle {
    /// Associated function (no `self`) — like a static method / constructor.
    fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Method: takes &self (borrow, read-only).
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// Tuple struct — fields by position. Great for units/newtypes.
struct Meters(f64);

// Enums: each variant can carry different data!
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Square(f64),
    Point,
}

impl Shape {
    fn area(&self) -> f64 {
        // `match` must be EXHAUSTIVE — forget a variant and it won't compile.
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Square(side) => side * side,
            Shape::Point => 0.0,
        }
    }
}

fn main() {
    let r1 = Rectangle::new(30.0, 50.0);
    let r2 = Rectangle { width: 10.0, ..Rectangle::new(0.0, 40.0) }; // update syntax
    println!("r1 = {r1:?}, area = {}", r1.area());
    println!("r1 can hold r2? {}", r1.can_hold(&r2));

    let d = Meters(42.0);
    println!("distance = {} m", d.0);

    let shapes = [Shape::Circle { radius: 1.0 }, Shape::Square(3.0), Shape::Point];
    for s in &shapes {
        println!("{s:?} has area {:.2}", s.area());
    }

    // ---- Option<T>: Rust has NO null. ----------------------------------
    let some_number: Option<i32> = Some(5);
    let nothing: Option<i32> = None;
    // You are FORCED to handle the empty case:
    match some_number {
        Some(n) => println!("got {n}"),
        None => println!("got nothing"),
    }
    println!("nothing + default = {}", nothing.unwrap_or(0));

    // `if let` — when you only care about one pattern:
    if let Some(n) = some_number {
        println!("if let saw {n}");
    }

    // ---- Pattern-matching power moves ------------------------------------
    let point = (0, 7);
    match point {
        (0, 0) => println!("origin"),
        (0, y) => println!("on y axis at {y}"),
        (x, 0) => println!("on x axis at {x}"),
        (x, y) => println!("at ({x}, {y})"),
    }

    let n = 5;
    match n {
        1..=4 => println!("small"),
        5 | 6 => println!("five or six"),         // OR patterns
        x if x % 2 == 0 => println!("big even"),  // match guards
        _ => println!("something else"),          // catch-all
    }
}
