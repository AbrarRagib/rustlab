//! DYNAMIC PROGRAMMING — the art of not solving the same subproblem twice.
//! Recipe: (1) define the state, (2) find the recurrence,
//! (3) set base cases, (4) decide iteration order (or memoize).

use std::collections::HashMap;

/// Fibonacci with memoization (top-down DP). O(n) instead of O(2^n).
pub fn fib_memo(n: u64, cache: &mut HashMap<u64, u64>) -> u64 {
    if n <= 1 { return n; }
    if let Some(&v) = cache.get(&n) { return v; }
    let v = fib_memo(n - 1, cache) + fib_memo(n - 2, cache);
    cache.insert(n, v);
    v
}

/// Fibonacci bottom-up with O(1) space — the fully optimized form.
pub fn fib(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n { (a, b) = (b, a + b); }
    a
}

/// Coin Change: fewest coins to make `amount`. None if impossible.
/// State: dp[a] = min coins for amount a. dp[a] = 1 + min(dp[a - coin]).
pub fn coin_change(coins: &[u64], amount: u64) -> Option<u64> {
    let amount = amount as usize;
    let mut dp = vec![u64::MAX; amount + 1];
    dp[0] = 0;
    for a in 1..=amount {
        for &c in coins {
            let c = c as usize;
            if c <= a && dp[a - c] != u64::MAX {
                dp[a] = dp[a].min(dp[a - c] + 1);
            }
        }
    }
    (dp[amount] != u64::MAX).then(|| dp[amount])
}

/// Longest Common Subsequence length — the classic 2-D table DP.
/// dp[i][j] = LCS of a[..i] and b[..j].
pub fn lcs(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1] + 1                  // chars match: extend
            } else {
                dp[i - 1][j].max(dp[i][j - 1])        // skip one char
            };
        }
    }
    dp[a.len()][b.len()]
}

/// 0/1 Knapsack: max value within weight capacity, each item used once.
/// Space-optimized 1-D dp; iterate weights DESCENDING so each item
/// is counted at most once.
pub fn knapsack(weights: &[usize], values: &[u64], capacity: usize) -> u64 {
    let mut dp = vec![0u64; capacity + 1];
    for (&w, &v) in weights.iter().zip(values) {
        for cap in (w..=capacity).rev() {
            dp[cap] = dp[cap].max(dp[cap - w] + v);
        }
    }
    dp[capacity]
}

/// Longest Increasing Subsequence in O(n log n) using patience sorting.
/// `tails[k]` = smallest possible tail of an increasing subsequence of
/// length k+1. Each element replaces its lower_bound slot or extends.
pub fn lis_length(nums: &[i64]) -> usize {
    let mut tails: Vec<i64> = Vec::new();
    for &x in nums {
        let pos = tails.partition_point(|&t| t < x); // binary search
        if pos == tails.len() { tails.push(x); } else { tails[pos] = x; }
    }
    tails.len()
}

/// Edit Distance (Levenshtein): min insert/delete/replace ops a -> b.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() { dp[i][0] = i; } // delete everything
    for j in 0..=b.len() { dp[0][j] = j; } // insert everything
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] {
                dp[i - 1][j - 1]
            } else {
                1 + dp[i - 1][j - 1]     // replace
                    .min(dp[i - 1][j])   // delete
                    .min(dp[i][j - 1])   // insert
            };
        }
    }
    dp[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci() {
        assert_eq!(fib(0), 0);
        assert_eq!(fib(10), 55);
        assert_eq!(fib(50), 12586269025);
        let mut cache = HashMap::new();
        assert_eq!(fib_memo(50, &mut cache), fib(50));
    }

    #[test]
    fn coin_change_cases() {
        assert_eq!(coin_change(&[1, 2, 5], 11), Some(3)); // 5+5+1
        assert_eq!(coin_change(&[2], 3), None);           // impossible
        assert_eq!(coin_change(&[1], 0), Some(0));
    }

    #[test]
    fn lcs_cases() {
        assert_eq!(lcs("abcde", "ace"), 3);
        assert_eq!(lcs("abc", "def"), 0);
    }

    #[test]
    fn knapsack_cases() {
        // items: (w=1,v=1) (w=3,v=4) (w=4,v=5) (w=5,v=7), capacity 7
        assert_eq!(knapsack(&[1, 3, 4, 5], &[1, 4, 5, 7], 7), 9); // 3+4 -> 4+5
    }

    #[test]
    fn lis_cases() {
        assert_eq!(lis_length(&[10, 9, 2, 5, 3, 7, 101, 18]), 4); // 2,3,7,18
        assert_eq!(lis_length(&[7, 7, 7]), 1);
        assert_eq!(lis_length(&[]), 0);
    }

    #[test]
    fn edit_distance_cases() {
        assert_eq!(edit_distance("horse", "ros"), 3);
        assert_eq!(edit_distance("intention", "execution"), 5);
        assert_eq!(edit_distance("", "abc"), 3);
    }
}
