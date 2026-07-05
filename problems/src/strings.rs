//! TOP STRING PROBLEMS

use std::collections::HashMap;

/// #20 Valid Parentheses — the canonical stack problem. O(n).
pub fn valid_parentheses(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' => if stack.pop() != Some('(') { return false; },
            ']' => if stack.pop() != Some('[') { return false; },
            '}' => if stack.pop() != Some('{') { return false; },
            _ => {} // ignore other characters
        }
    }
    stack.is_empty()
}

/// #3 Longest Substring Without Repeating Characters — sliding window.
/// Window [left..=right] always holds unique chars; on repeat, jump `left`
/// just past the previous occurrence. O(n) time.
pub fn longest_unique_substring(s: &str) -> usize {
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut left = 0;
    let mut best = 0;
    for (right, c) in s.chars().enumerate() {
        if let Some(&prev) = last_seen.get(&c) {
            if prev >= left {
                left = prev + 1; // shrink window past the duplicate
            }
        }
        last_seen.insert(c, right);
        best = best.max(right - left + 1);
    }
    best
}

/// #242 Valid Anagram — count characters. O(n).
pub fn is_anagram(a: &str, b: &str) -> bool {
    let count = |s: &str| {
        let mut m: HashMap<char, i64> = HashMap::new();
        for c in s.chars() { *m.entry(c).or_insert(0) += 1; }
        m
    };
    count(a) == count(b)
}

/// #49 Group Anagrams — bucket by sorted character key. O(n · k log k).
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    for &w in words {
        let mut key: Vec<char> = w.chars().collect();
        key.sort_unstable();
        groups.entry(key).or_default().push(w.to_string());
    }
    let mut out: Vec<Vec<String>> = groups.into_values().collect();
    for g in &mut out { g.sort(); } // deterministic for testing
    out.sort();
    out
}

/// #5 Longest Palindromic Substring — expand around each center. O(n²).
pub fn longest_palindrome(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.is_empty() { return String::new(); }
    let (mut best_start, mut best_len) = (0usize, 1usize);

    let expand = |mut l: isize, mut r: isize| -> (usize, usize) {
        while l >= 0 && (r as usize) < chars.len() && chars[l as usize] == chars[r as usize] {
            l -= 1;
            r += 1;
        }
        ((l + 1) as usize, (r - l - 1) as usize) // (start, length)
    };

    for i in 0..chars.len() as isize {
        for (start, len) in [expand(i, i), expand(i, i + 1)] { // odd & even centers
            if len > best_len {
                (best_start, best_len) = (start, len);
            }
        }
    }
    chars[best_start..best_start + best_len].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parens() {
        assert!(valid_parentheses("()[]{}"));
        assert!(valid_parentheses("{[()]}"));
        assert!(!valid_parentheses("(]"));
        assert!(!valid_parentheses("(("));
        assert!(valid_parentheses(""));
    }

    #[test]
    fn sliding_window() {
        assert_eq!(longest_unique_substring("abcabcbb"), 3); // "abc"
        assert_eq!(longest_unique_substring("bbbbb"), 1);
        assert_eq!(longest_unique_substring("pwwkew"), 3);   // "wke"
        assert_eq!(longest_unique_substring(""), 0);
    }

    #[test]
    fn anagrams() {
        assert!(is_anagram("anagram", "nagaram"));
        assert!(!is_anagram("rat", "car"));
    }

    #[test]
    fn grouping() {
        let groups = group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]);
        assert!(groups.contains(&vec!["ate".to_string(), "eat".to_string(), "tea".to_string()]));
        assert!(groups.contains(&vec!["bat".to_string()]));
        assert_eq!(groups.len(), 3);
    }

    #[test]
    fn palindromic_substring() {
        let ans = longest_palindrome("babad");
        assert!(ans == "bab" || ans == "aba");
        assert_eq!(longest_palindrome("cbbd"), "bb");
        assert_eq!(longest_palindrome("a"), "a");
    }
}

/// #76 Minimum Window Substring (HARD) — shrinking sliding window.
/// Grow `right` until the window covers all of t's characters
/// (with multiplicity), then shrink `left` as far as possible,
/// recording the best window. O(|s| + |t|).
pub fn min_window(s: &str, t: &str) -> String {
    if t.is_empty() || s.len() < t.len() {
        return String::new();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut need: HashMap<char, i64> = HashMap::new();
    for c in t.chars() {
        *need.entry(c).or_insert(0) += 1;
    }
    let mut missing = t.chars().count() as i64; // chars still required
    let (mut best_start, mut best_len) = (0usize, usize::MAX);
    let mut left = 0;

    for (right, &c) in chars.iter().enumerate() {
        if let Some(cnt) = need.get_mut(&c) {
            if *cnt > 0 { missing -= 1; } // this occurrence was needed
            *cnt -= 1;                    // negative = surplus in window
        }
        while missing == 0 { // window covers t — try shrinking
            if right - left + 1 < best_len {
                best_len = right - left + 1;
                best_start = left;
            }
            let lc = chars[left];
            if let Some(cnt) = need.get_mut(&lc) {
                *cnt += 1;
                if *cnt > 0 { missing += 1; } // dropped a required char
            }
            left += 1;
        }
    }
    if best_len == usize::MAX {
        String::new()
    } else {
        chars[best_start..best_start + best_len].iter().collect()
    }
}

#[cfg(test)]
mod min_window_tests {
    use super::*;

    #[test]
    fn window_cases() {
        assert_eq!(min_window("ADOBECODEBANC", "ABC"), "BANC");
        assert_eq!(min_window("a", "a"), "a");
        assert_eq!(min_window("a", "aa"), ""); // needs two 'a's
        assert_eq!(min_window("aa", "aa"), "aa");
    }
}
