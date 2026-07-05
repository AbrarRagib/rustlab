//! SORTING — from teaching classics to production workhorses.
//!
//! | Algorithm  | Time (avg)  | Space    | Stable | Notes                    |
//! |------------|-------------|----------|--------|--------------------------|
//! | Bubble     | O(n²)       | O(1)     | yes    | teaching only            |
//! | Insertion  | O(n²)       | O(1)     | yes    | great for tiny/near-sorted |
//! | Merge      | O(n log n)  | O(n)     | yes    | guaranteed n log n       |
//! | Quick      | O(n log n)  | O(log n) | no     | fastest in practice      |
//! | Counting   | O(n + k)    | O(k)     | yes    | small integer ranges     |
//! In production: `slice.sort()` (stable) or `sort_unstable()` (faster).

pub fn bubble_sort<T: Ord>(arr: &mut [T]) {
    let n = arr.len();
    for i in 0..n {
        let mut swapped = false;
        for j in 0..n.saturating_sub(i + 1) {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
        if !swapped { break; } // already sorted — early exit
    }
}

pub fn insertion_sort<T: Ord>(arr: &mut [T]) {
    for i in 1..arr.len() {
        let mut j = i;
        // Shift the new element left until it sits in order.
        while j > 0 && arr[j - 1] > arr[j] {
            arr.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// Merge sort: split in half, sort each, merge. Divide and conquer.
pub fn merge_sort<T: Ord + Clone>(arr: &[T]) -> Vec<T> {
    if arr.len() <= 1 {
        return arr.to_vec();
    }
    let mid = arr.len() / 2;
    let left = merge_sort(&arr[..mid]);
    let right = merge_sort(&arr[mid..]);
    merge(&left, &right)
}

fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] <= b[j] { out.push(a[i].clone()); i += 1; }
        else            { out.push(b[j].clone()); j += 1; }
    }
    out.extend_from_slice(&a[i..]); // one of these is empty
    out.extend_from_slice(&b[j..]);
    out
}

/// Quicksort (in place, Lomuto partition, last element as pivot).
pub fn quick_sort<T: Ord>(arr: &mut [T]) {
    if arr.len() <= 1 { return; }
    let pivot = partition(arr);
    let (left, right) = arr.split_at_mut(pivot);
    quick_sort(left);
    quick_sort(&mut right[1..]); // skip the pivot — it's already placed
}

fn partition<T: Ord>(arr: &mut [T]) -> usize {
    let pivot = arr.len() - 1;
    let mut store = 0;
    for i in 0..pivot {
        if arr[i] <= arr[pivot] {
            arr.swap(i, store);
            store += 1;
        }
    }
    arr.swap(store, pivot);
    store
}

/// Counting sort — O(n + k), only for non-negative ints with small max.
pub fn counting_sort(arr: &[usize], max_value: usize) -> Vec<usize> {
    let mut counts = vec![0usize; max_value + 1];
    for &x in arr { counts[x] += 1; }
    let mut out = Vec::with_capacity(arr.len());
    for (value, &count) in counts.iter().enumerate() {
        out.extend(std::iter::repeat(value).take(count));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cases() -> Vec<Vec<i32>> {
        vec![
            vec![],
            vec![1],
            vec![5, 2, 9, 1, 7],
            vec![3, 3, 1, 2, 2],
            vec![9, 8, 7, 6, 5], // reverse sorted
            vec![1, 2, 3, 4],    // already sorted
        ]
    }

    #[test]
    fn all_sorts_agree_with_std() {
        for case in cases() {
            let mut expected = case.clone();
            expected.sort();

            let mut b = case.clone(); bubble_sort(&mut b);
            let mut i = case.clone(); insertion_sort(&mut i);
            let m = merge_sort(&case);
            let mut q = case.clone(); quick_sort(&mut q);

            assert_eq!(b, expected);
            assert_eq!(i, expected);
            assert_eq!(m, expected);
            assert_eq!(q, expected);
        }
    }

    #[test]
    fn counting_sort_works() {
        assert_eq!(counting_sort(&[4, 2, 2, 8, 3, 3, 1], 8),
                   vec![1, 2, 2, 3, 3, 4, 8]);
    }
}
