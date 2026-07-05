//! SEARCHING — binary search and its powerful cousins.
//! Binary search is easy to describe and famously easy to get wrong;
//! these implementations are carefully overflow-safe and off-by-one-safe.

/// Linear search — O(n). Works on unsorted data.
pub fn linear_search<T: PartialEq>(arr: &[T], target: &T) -> Option<usize> {
    arr.iter().position(|x| x == target)
}

/// Binary search — O(log n). REQUIRES sorted input.
pub fn binary_search<T: Ord>(arr: &[T], target: &T) -> Option<usize> {
    let (mut lo, mut hi) = (0usize, arr.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2; // avoids overflow vs (lo + hi) / 2
        match arr[mid].cmp(target) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    None
}

/// First index where arr[i] >= target ("lower bound").
/// The building block for insert positions, ranges, counting, LIS...
pub fn lower_bound<T: Ord>(arr: &[T], target: &T) -> usize {
    let (mut lo, mut hi) = (0usize, arr.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] < *target { lo = mid + 1; } else { hi = mid; }
    }
    lo
}

/// First index where arr[i] > target ("upper bound").
pub fn upper_bound<T: Ord>(arr: &[T], target: &T) -> usize {
    let (mut lo, mut hi) = (0usize, arr.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if arr[mid] <= *target { lo = mid + 1; } else { hi = mid; }
    }
    lo
}

/// Binary search on the ANSWER — a huge competitive-programming pattern.
/// Finds the smallest x in [lo, hi] where predicate(x) is true
/// (predicate must be monotone: false...false true...true).
pub fn binary_search_answer<F: Fn(u64) -> bool>(mut lo: u64, mut hi: u64, pred: F) -> u64 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(mid) { hi = mid; } else { lo = mid + 1; }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_finds_all_positions() {
        let arr = [1, 3, 5, 7, 9, 11];
        for (i, x) in arr.iter().enumerate() {
            assert_eq!(binary_search(&arr, x), Some(i));
        }
        assert_eq!(binary_search(&arr, &4), None);
        assert_eq!(binary_search::<i32>(&[], &1), None);
    }

    #[test]
    fn bounds() {
        let arr = [1, 2, 2, 2, 3, 5];
        assert_eq!(lower_bound(&arr, &2), 1); // first 2
        assert_eq!(upper_bound(&arr, &2), 4); // just past last 2
        assert_eq!(upper_bound(&arr, &2) - lower_bound(&arr, &2), 3); // count of 2s
        assert_eq!(lower_bound(&arr, &4), 5); // insert position for 4
    }

    #[test]
    fn search_on_answer_integer_sqrt() {
        // smallest x with x*x >= 1000  ->  32 (since 31² = 961, 32² = 1024)
        assert_eq!(binary_search_answer(0, 1000, |x| x * x >= 1000), 32);
    }

    #[test]
    fn linear() {
        assert_eq!(linear_search(&[4, 2, 7], &7), Some(2));
        assert_eq!(linear_search(&[4, 2, 7], &9), None);
    }
}
