//! HARD PROBLEMS — the famous ones.

use std::collections::VecDeque;

/// #42 Trapping Rain Water — two pointers. O(n) time, O(1) space.
/// Water above bar i = min(max_left, max_right) - height[i].
/// Move the pointer on the side with the smaller max: that side's
/// answer is already determined, no matter what's on the other side.
pub fn trap(height: &[u64]) -> u64 {
    if height.len() < 3 { return 0; }
    let (mut l, mut r) = (0usize, height.len() - 1);
    let (mut max_l, mut max_r) = (0u64, 0u64);
    let mut water = 0;
    while l < r {
        if height[l] < height[r] {
            max_l = max_l.max(height[l]);
            water += max_l - height[l];
            l += 1;
        } else {
            max_r = max_r.max(height[r]);
            water += max_r - height[r];
            r -= 1;
        }
    }
    water
}

/// #239 Sliding Window Maximum — monotonic deque. O(n).
/// The deque stores INDICES with strictly decreasing values; the front
/// is always the max of the current window. Each index enters and
/// leaves the deque at most once => linear time.
pub fn max_sliding_window(nums: &[i64], k: usize) -> Vec<i64> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::new();
    for (i, &x) in nums.iter().enumerate() {
        // Drop indices that fell out of the window on the left.
        if dq.front().map_or(false, |&f| f + k <= i) {
            dq.pop_front();
        }
        // Drop smaller values from the back — they can never be the max again.
        while dq.back().map_or(false, |&b| nums[b] <= x) {
            dq.pop_back();
        }
        dq.push_back(i);
        if i + 1 >= k {
            out.push(nums[*dq.front().unwrap()]);
        }
    }
    out
}

/// #4 Median of Two Sorted Arrays — binary search partition. O(log(min(m,n))).
/// Partition the shorter array so that left halves of both arrays together
/// contain exactly half of all elements, with max(left) <= min(right).
pub fn median_two_sorted(a: &[i64], b: &[i64]) -> f64 {
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let (m, n) = (a.len(), b.len());
    assert!(m + n > 0, "arrays cannot both be empty");
    let half = (m + n + 1) / 2;

    let (mut lo, mut hi) = (0usize, m);
    loop {
        let i = (lo + hi) / 2;   // elements taken from a's left side
        let j = half - i;        // elements taken from b's left side
        let a_left  = if i == 0 { i64::MIN } else { a[i - 1] };
        let a_right = if i == m { i64::MAX } else { a[i] };
        let b_left  = if j == 0 { i64::MIN } else { b[j - 1] };
        let b_right = if j == n { i64::MAX } else { b[j] };

        if a_left <= b_right && b_left <= a_right {
            // valid partition found
            return if (m + n) % 2 == 1 {
                a_left.max(b_left) as f64
            } else {
                (a_left.max(b_left) as f64 + a_right.min(b_right) as f64) / 2.0
            };
        } else if a_left > b_right {
            hi = i - 1; // took too many from a
        } else {
            lo = i + 1; // took too few from a
        }
    }
}

/// #200 Number of Islands — flood fill (DFS) on a grid. O(rows · cols).
pub fn num_islands(grid: &mut Vec<Vec<u8>>) -> usize {
    let (rows, cols) = (grid.len(), grid.first().map_or(0, |r| r.len()));
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'1' {
                count += 1;
                sink(grid, r, c); // erase the whole island
            }
        }
    }
    count
}

fn sink(grid: &mut Vec<Vec<u8>>, r: usize, c: usize) {
    if r >= grid.len() || c >= grid[0].len() || grid[r][c] != b'1' {
        return;
    }
    grid[r][c] = b'0';
    sink(grid, r + 1, c);
    sink(grid, r, c + 1);
    if r > 0 { sink(grid, r - 1, c); }
    if c > 0 { sink(grid, r, c - 1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trap_cases() {
        assert_eq!(trap(&[0, 1, 0, 2, 1, 0, 1, 3, 2, 1, 2, 1]), 6);
        assert_eq!(trap(&[4, 2, 0, 3, 2, 5]), 9);
        assert_eq!(trap(&[1, 2, 3]), 0);
    }

    #[test]
    fn window_max_cases() {
        assert_eq!(
            max_sliding_window(&[1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(max_sliding_window(&[1], 1), vec![1]);
    }

    #[test]
    fn median_cases() {
        assert_eq!(median_two_sorted(&[1, 3], &[2]), 2.0);
        assert_eq!(median_two_sorted(&[1, 2], &[3, 4]), 2.5);
        assert_eq!(median_two_sorted(&[], &[1]), 1.0);
        assert_eq!(median_two_sorted(&[2, 2, 4, 4], &[2, 2, 4, 4]), 3.0);
    }

    #[test]
    fn islands_cases() {
        let mut grid = vec![
            b"11000".to_vec(),
            b"11000".to_vec(),
            b"00100".to_vec(),
            b"00011".to_vec(),
        ];
        assert_eq!(num_islands(&mut grid), 3);
    }
}

// ═══════════════════════════════════════════════════════════════════
//  MORE HARD CLASSICS
// ═══════════════════════════════════════════════════════════════════

/// #84 Largest Rectangle in Histogram — monotonic stack. O(n).
/// Stack holds indices of bars with INCREASING heights. When a shorter
/// bar arrives, every taller bar on the stack has found its right
/// boundary; its left boundary is the index below it on the stack.
/// A virtual height-0 bar at the end flushes the stack.
pub fn largest_rectangle_area(heights: &[u64]) -> u64 {
    let mut stack: Vec<usize> = Vec::new();
    let mut best = 0u64;
    for i in 0..=heights.len() {
        let h = if i == heights.len() { 0 } else { heights[i] }; // sentinel
        while let Some(&top) = stack.last() {
            if heights[top] <= h { break; }
            stack.pop();
            let width = match stack.last() {
                Some(&left) => i - left - 1, // bounded by next-shorter bars
                None => i,                   // extends all the way left
            };
            best = best.max(heights[top] * width as u64);
        }
        stack.push(i);
    }
    best
}

/// #41 First Missing Positive — O(n) time, O(1) extra space.
/// Cyclic sort trick: value v belongs at index v-1. Swap every value
/// into its home; the first index whose value is wrong is the answer.
pub fn first_missing_positive(nums: &mut [i64]) -> i64 {
    let n = nums.len();
    for i in 0..n {
        // Keep swapping nums[i] toward its home slot until it can't move.
        while nums[i] >= 1
            && (nums[i] as usize) <= n
            && nums[nums[i] as usize - 1] != nums[i]
        {
            let home = nums[i] as usize - 1;
            nums.swap(i, home);
        }
    }
    for (i, &x) in nums.iter().enumerate() {
        if x != i as i64 + 1 {
            return i as i64 + 1;
        }
    }
    n as i64 + 1
}

/// #23 Merge k Sorted Lists — min-heap of (value, list, position). 
/// O(N log k) where N = total elements, k = number of lists.
pub fn merge_k_sorted(lists: &[Vec<i64>]) -> Vec<i64> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    let mut heap = BinaryHeap::new();
    for (li, list) in lists.iter().enumerate() {
        if let Some(&first) = list.first() {
            heap.push(Reverse((first, li, 0usize))); // seed with each head
        }
    }
    let mut out = Vec::with_capacity(lists.iter().map(Vec::len).sum());
    while let Some(Reverse((val, li, ei))) = heap.pop() {
        out.push(val);
        if let Some(&next) = lists[li].get(ei + 1) {
            heap.push(Reverse((next, li, ei + 1))); // advance that list
        }
    }
    out
}

/// #128 Longest Consecutive Sequence — HashSet, O(n).
/// Key insight: only start counting from numbers that BEGIN a run
/// (x where x-1 is absent) — each element is then visited at most twice.
pub fn longest_consecutive(nums: &[i64]) -> usize {
    let set: std::collections::HashSet<i64> = nums.iter().copied().collect();
    let mut best = 0;
    for &x in &set {
        if !set.contains(&(x - 1)) {
            let mut len = 1i64;
            while set.contains(&(x + len)) { len += 1; }
            best = best.max(len as usize);
        }
    }
    best
}

/// #127 Word Ladder — BFS over the implicit word graph. Each dequeue
/// tries all 25 single-letter mutations; removing visited words from
/// the set doubles as the "visited" check.
pub fn ladder_length(begin: &str, end: &str, word_list: &[&str]) -> usize {
    use std::collections::HashSet;

    let mut dict: HashSet<Vec<u8>> = word_list.iter().map(|w| w.bytes().collect()).collect();
    let end: Vec<u8> = end.bytes().collect();
    if !dict.contains(&end) { return 0; }

    let mut queue: VecDeque<(Vec<u8>, usize)> = VecDeque::new();
    queue.push_back((begin.bytes().collect(), 1));
    while let Some((word, steps)) = queue.pop_front() {
        if word == end { return steps; }
        for i in 0..word.len() {
            for c in b'a'..=b'z' {
                if c == word[i] { continue; }
                let mut next = word.clone();
                next[i] = c;
                if dict.remove(&next) { // unvisited dictionary word
                    queue.push_back((next, steps + 1));
                }
            }
        }
    }
    0
}

#[cfg(test)]
mod more_tests {
    use super::*;

    #[test]
    fn histogram_cases() {
        assert_eq!(largest_rectangle_area(&[2, 1, 5, 6, 2, 3]), 10); // bars 5,6
        assert_eq!(largest_rectangle_area(&[2, 4]), 4);
        assert_eq!(largest_rectangle_area(&[5, 5, 5]), 15);
        assert_eq!(largest_rectangle_area(&[]), 0);
    }

    #[test]
    fn first_missing_cases() {
        assert_eq!(first_missing_positive(&mut [1, 2, 0]), 3);
        assert_eq!(first_missing_positive(&mut [3, 4, -1, 1]), 2);
        assert_eq!(first_missing_positive(&mut [7, 8, 9, 11, 12]), 1);
        assert_eq!(first_missing_positive(&mut [1, 1]), 2);
        assert_eq!(first_missing_positive(&mut []), 1);
    }

    #[test]
    fn merge_k_cases() {
        assert_eq!(
            merge_k_sorted(&[vec![1, 4, 5], vec![1, 3, 4], vec![2, 6]]),
            vec![1, 1, 2, 3, 4, 4, 5, 6]
        );
        assert_eq!(merge_k_sorted(&[]), Vec::<i64>::new());
        assert_eq!(merge_k_sorted(&[vec![], vec![1]]), vec![1]);
    }

    #[test]
    fn consecutive_cases() {
        assert_eq!(longest_consecutive(&[100, 4, 200, 1, 3, 2]), 4); // 1..=4
        assert_eq!(longest_consecutive(&[0, 3, 7, 2, 5, 8, 4, 6, 0, 1]), 9);
        assert_eq!(longest_consecutive(&[]), 0);
    }

    #[test]
    fn word_ladder_cases() {
        assert_eq!(
            ladder_length("hit", "cog", &["hot", "dot", "dog", "lot", "log", "cog"]),
            5 // hit -> hot -> dot -> dog -> cog
        );
        assert_eq!(
            ladder_length("hit", "cog", &["hot", "dot", "dog", "lot", "log"]),
            0 // "cog" not in dictionary
        );
    }
}
