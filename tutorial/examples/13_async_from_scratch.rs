//! CHAPTER 13 — ASYNC, DEMYSTIFIED (very advanced!)
//! Run me: `cargo run --example 13_async_from_scratch`
//!
//! Most tutorials say "just use tokio". Here we build a tiny EXECUTOR from
//! the standard library alone, so you understand what tokio actually does:
//!
//!   * a Future is a state machine with one method: poll()
//!   * poll returns Ready(value) or Pending
//!   * if Pending, the future stores a Waker and later calls wake()
//!   * the executor sleeps until woken, then polls again
//! That's the whole magic trick.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

// ---- A minimal executor: block_on -----------------------------------------
struct ParkWaker {
    signal: Arc<(Mutex<bool>, Condvar)>,
}

impl Wake for ParkWaker {
    fn wake(self: Arc<Self>) {
        let (lock, cvar) = &*self.signal;
        *lock.lock().unwrap() = true;
        cvar.notify_one(); // "executor, wake up and poll again!"
    }
}

fn block_on<F: Future>(mut future: F) -> F::Output {
    let signal = Arc::new((Mutex::new(false), Condvar::new()));
    let waker = Waker::from(Arc::new(ParkWaker { signal: signal.clone() }));
    let mut cx = Context::from_waker(&waker);

    // SAFETY: `future` is a local we never move again after pinning.
    let mut future = unsafe { Pin::new_unchecked(&mut future) };

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => {
                // Sleep until some Waker fires. Zero busy-waiting.
                let (lock, cvar) = &*signal;
                let mut woken = lock.lock().unwrap();
                while !*woken {
                    woken = cvar.wait(woken).unwrap();
                }
                *woken = false;
            }
        }
    }
}

// ---- A leaf Future: a timer -------------------------------------------------
struct Timer {
    deadline: Instant,
    started: bool,
}

fn sleep(d: Duration) -> Timer {
    Timer { deadline: Instant::now() + d, started: false }
}

impl Future for Timer {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if Instant::now() >= self.deadline {
            return Poll::Ready(());
        }
        if !self.started {
            self.started = true;
            // Spawn a helper thread that calls wake() at the deadline.
            // (tokio does this with one smart timer wheel, not a thread each.)
            let waker = cx.waker().clone();
            let deadline = self.deadline;
            thread::spawn(move || {
                let now = Instant::now();
                if deadline > now { thread::sleep(deadline - now); }
                waker.wake();
            });
        }
        Poll::Pending
    }
}

// ---- async fn: the compiler writes the state machine FOR you -----------------
async fn brew_coffee() -> &'static str {
    println!("  grinding beans...");
    sleep(Duration::from_millis(100)).await; // yields to the executor here
    println!("  brewing...");
    sleep(Duration::from_millis(150)).await; // ...and here
    "☕ coffee ready"
}

async fn make_breakfast() -> String {
    let coffee = brew_coffee().await; // futures compose like normal calls
    format!("{coffee} + 🍞 toast")
}

fn main() {
    println!("running async code with OUR OWN executor, no dependencies:");
    let t0 = Instant::now();
    let meal = block_on(make_breakfast());
    println!("{meal} (took {:?})", t0.elapsed());
    // Next steps in the wild: tokio/async-std executors, join!/select!,
    // async channels, Pin deep-dive, Send/Sync bounds on futures.
}
