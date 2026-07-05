//! CHAPTER 14 — CAPSTONE: A TASK MANAGER
//! Run me: `cargo run --example 14_capstone_project`
//!
//! Everything so far, combined into one small, realistic program:
//! structs + enums + traits + generics + Result + iterators + HashMap.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority { Low, Medium, High }

#[derive(Debug, Clone, PartialEq)]
enum Status { Todo, InProgress, Done }

#[derive(Debug, Clone)]
struct Task {
    id: u32,
    title: String,
    priority: Priority,
    status: Status,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let icon = match self.status {
            Status::Todo => "[ ]",
            Status::InProgress => "[~]",
            Status::Done => "[x]",
        };
        write!(f, "{icon} #{} {:?} — {}", self.id, self.priority, self.title)
    }
}

#[derive(Debug, PartialEq)]
enum BoardError {
    NotFound(u32),
    AlreadyDone(u32),
}

impl fmt::Display for BoardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoardError::NotFound(id) => write!(f, "task #{id} not found"),
            BoardError::AlreadyDone(id) => write!(f, "task #{id} is already done"),
        }
    }
}

#[derive(Default)]
struct Board {
    tasks: HashMap<u32, Task>,
    next_id: u32,
}

impl Board {
    fn add(&mut self, title: &str, priority: Priority) -> u32 {
        self.next_id += 1;
        let id = self.next_id;
        self.tasks.insert(id, Task {
            id,
            title: title.to_string(),
            priority,
            status: Status::Todo,
        });
        id
    }

    fn advance(&mut self, id: u32) -> Result<&Task, BoardError> {
        let task = self.tasks.get_mut(&id).ok_or(BoardError::NotFound(id))?;
        task.status = match task.status {
            Status::Todo => Status::InProgress,
            Status::InProgress => Status::Done,
            Status::Done => return Err(BoardError::AlreadyDone(id)),
        };
        Ok(task)
    }

    /// Iterator-powered querying — returns tasks sorted by priority (desc).
    fn pending_by_priority(&self) -> Vec<&Task> {
        let mut pending: Vec<&Task> = self
            .tasks
            .values()
            .filter(|t| t.status != Status::Done)
            .collect();
        pending.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
        pending
    }

    fn stats(&self) -> HashMap<&'static str, usize> {
        let mut m = HashMap::new();
        for t in self.tasks.values() {
            let key = match t.status {
                Status::Todo => "todo",
                Status::InProgress => "in_progress",
                Status::Done => "done",
            };
            *m.entry(key).or_insert(0) += 1;
        }
        m
    }
}

fn main() {
    let mut board = Board::default();
    let write_docs = board.add("Write documentation", Priority::Medium);
    let fix_bug = board.add("Fix login bug", Priority::High);
    board.add("Refactor tests", Priority::Low);

    board.advance(fix_bug).unwrap();     // Todo -> InProgress
    board.advance(fix_bug).unwrap();     // InProgress -> Done
    board.advance(write_docs).unwrap();  // Todo -> InProgress

    println!("── Pending (highest priority first) ──");
    for task in board.pending_by_priority() {
        println!("{task}");
    }

    println!("\n── Error handling in action ──");
    match board.advance(fix_bug) {
        Ok(t) => println!("advanced: {t}"),
        Err(e) => println!("error: {e}"),
    }
    match board.advance(999) {
        Ok(t) => println!("advanced: {t}"),
        Err(e) => println!("error: {e}"),
    }

    println!("\n── Stats ──\n{:?}", board.stats());
}
