//! TOP ARRAY PROBLEMS

use std::collections::HashMap;

/// #1 Two Sum — HashMap one-pass. O(n) time, O(n) space.
/// For each number, check if its complement was already seen.
pub fn two_sum(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    let mut seen: HashMap<i64, usize> = HashMap::new();
    for (i, &x) in nums.iter().enumerate() {
        if let Some(&j) = seen.get(&(target - x)) {
            return Some((j, i));
        }
        seen.insert(x, i);
    }
    None
}

/// #121 Best Time to Buy & Sell Stock — one pass, track min so far.
/// O(n) time, O(1) space.
pub fn max_profit(prices: &[u64]) -> u64 {
    let mut min_price = u64::MAX;
    let mut best = 0;
    for &p in prices {
        min_price = min_price.min(p);
        best = best.max(p - min_price);
    }
    best
}

/// #53 Maximum Subarray — Kadane's algorithm. O(n) time, O(1) space.
/// Insight: a running sum that goes negative can never help; restart.
pub fn max_subarray(nums: &[i64]) -> i64 {
    let mut best = i64::MIN;
    let mut current = 0;
    for &x in nums {
        current = x.max(current + x); // extend, or start fresh at x
        best = best.max(current);
    }
    best
}

/// #238 Product of Array Except Self — no division allowed!
/// prefix products forward, suffix products backward. O(n) / O(1) extra.
pub fn product_except_self(nums: &[i64]) -> Vec<i64> {
    let n = nums.len();
    let mut out = vec![1i64; n];
    let mut prefix = 1;
    for i in 0..n {
        out[i] = prefix;       // product of everything left of i
        prefix *= nums[i];
    }
    let mut suffix = 1;
    for i in (0..n).rev() {
        out[i] *= suffix;      // times product of everything right of i
        suffix *= nums[i];
    }
    out
}

/// #56 Merge Intervals — sort by start, then sweep and merge overlaps.
/// O(n log n) time.
pub fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if intervals.is_empty() { return intervals; }
    intervals.sort_by_key(|iv| iv.0);
    let mut merged = vec![intervals[0]];
    for &(start, end) in &intervals[1..] {
        let last = merged.last_mut().unwrap();
        if start <= last.1 {
            last.1 = last.1.max(end); // overlap: extend
        } else {
            merged.push((start, end)); // gap: new interval
        }
    }
    merged
}

/// #217 Contains Duplicate — HashSet. O(n).
pub fn contains_duplicate(nums: &[i64]) -> bool {
    let mut seen = std::collections::HashSet::new();
    nums.iter().any(|&x| !seen.insert(x)) // insert returns false if present
}

/// #189 Rotate Array right by k — the elegant triple-reverse trick. O(n)/O(1).
pub fn rotate(nums: &mut [i64], k: usize) {
    if nums.is_empty() { return; }
    let k = k % nums.len();
    nums.reverse();
    nums[..k].reverse();
    nums[k..].reverse();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_cases() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[1, 2], 10), None);
    }

    #[test]
    fn max_profit_cases() {
        assert_eq!(max_profit(&[7, 1, 5, 3, 6, 4]), 5); // buy 1, sell 6
        assert_eq!(max_profit(&[7, 6, 4, 3, 1]), 0);    // only losses
    }

    #[test]
    fn kadane_cases() {
        assert_eq!(max_subarray(&[-2, 1, -3, 4, -1, 2, 1, -5, 4]), 6); // [4,-1,2,1]
        assert_eq!(max_subarray(&[-3, -1, -2]), -1); // all negative
    }

    #[test]
    fn product_cases() {
        assert_eq!(product_except_self(&[1, 2, 3, 4]), vec![24, 12, 8, 6]);
        assert_eq!(product_except_self(&[-1, 1, 0, -3, 3]), vec![0, 0, 9, 0, 0]);
    }

    #[test]
    fn merge_cases() {
        assert_eq!(
            merge_intervals(vec![(1, 3), (2, 6), (8, 10), (15, 18)]),
            vec![(1, 6), (8, 10), (15, 18)]
        );
        assert_eq!(merge_intervals(vec![(1, 4), (4, 5)]), vec![(1, 5)]);
    }

    #[test]
    fn duplicate_cases() {
        assert!(contains_duplicate(&[1, 2, 3, 1]));
        assert!(!contains_duplicate(&[1, 2, 3, 4]));
    }

    #[test]
    fn rotate_cases() {
        let mut a = [1, 2, 3, 4, 5, 6, 7];
        rotate(&mut a, 3);
        assert_eq!(a, [5, 6, 7, 1, 2, 3, 4]);
    }
}
