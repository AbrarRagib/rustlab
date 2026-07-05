//! HARD DYNAMIC-PROGRAMMING PROBLEMS — the boss fights of DP.

/// #10 Regular Expression Matching — '.' matches any char, '*' matches
/// zero or more of the PRECEDING element. Full-string match.
/// dp[i][j] = does s[..i] match p[..j]?  O(n·m) time and space.
pub fn is_match(s: &str, p: &str) -> bool {
    let s: Vec<char> = s.chars().collect();
    let p: Vec<char> = p.chars().collect();
    let (n, m) = (s.len(), p.len());
    let mut dp = vec![vec![false; m + 1]; n + 1];
    dp[0][0] = true; // empty matches empty

    // Empty string vs patterns like a*, a*b*, ... ('*' can erase its char).
    for j in 2..=m {
        if p[j - 1] == '*' {
            dp[0][j] = dp[0][j - 2];
        }
    }

    for i in 1..=n {
        for j in 1..=m {
            dp[i][j] = if p[j - 1] == '*' {
                // Option A: use zero copies of p[j-2]   -> dp[i][j-2]
                // Option B: use one more copy (if the char fits) -> dp[i-1][j]
                dp[i][j - 2]
                    || ((p[j - 2] == '.' || p[j - 2] == s[i - 1]) && dp[i - 1][j])
            } else {
                // Plain char or '.': both strings consume one character.
                (p[j - 1] == '.' || p[j - 1] == s[i - 1]) && dp[i - 1][j - 1]
            };
        }
    }
    dp[n][m]
}

/// #312 Burst Balloons — interval DP, the "think about the LAST balloon"
/// trick. Pad with 1s. dp[l][r] = max coins from bursting everything
/// strictly between l and r. Choosing k as the LAST burst in (l, r)
/// makes its neighbors exactly a[l] and a[r]. O(n³).
pub fn max_coins(nums: &[u64]) -> u64 {
    let mut a = Vec::with_capacity(nums.len() + 2);
    a.push(1);
    a.extend_from_slice(nums);
    a.push(1);
    let n = a.len();
    let mut dp = vec![vec![0u64; n]; n];

    for len in 2..n {                 // gap between l and r
        for l in 0..n - len {
            let r = l + len;
            for k in l + 1..r {       // k = last balloon burst in (l, r)
                dp[l][r] = dp[l][r]
                    .max(dp[l][k] + dp[k][r] + a[l] * a[k] * a[r]);
            }
        }
    }
    dp[0][n - 1]
}

/// #115 Distinct Subsequences — count the ways t appears in s as a
/// subsequence. 1-D dp over t, iterated in REVERSE so each character of
/// s is used at most once per way. O(n·m) time, O(m) space.
pub fn num_distinct(s: &str, t: &str) -> u64 {
    let t: Vec<char> = t.chars().collect();
    let mut dp = vec![0u64; t.len() + 1];
    dp[0] = 1; // the empty target matches in exactly one way
    for sc in s.chars() {
        for j in (1..=t.len()).rev() {
            if t[j - 1] == sc {
                dp[j] += dp[j - 1]; // extend every partial match by sc
            }
        }
    }
    dp[t.len()]
}

/// #32 Longest Valid Parentheses — stack of indices. O(n).
/// The stack bottom always holds the index of the last UNMATCHED ')'
/// (or the -1 sentinel); the distance to it is the current valid run.
pub fn longest_valid_parentheses(s: &str) -> usize {
    let mut stack: Vec<isize> = vec![-1]; // sentinel "wall"
    let mut best: isize = 0;
    for (i, c) in s.chars().enumerate() {
        let i = i as isize;
        if c == '(' {
            stack.push(i);
        } else {
            stack.pop();
            match stack.last() {
                Some(&wall) => best = best.max(i - wall),
                None => stack.push(i), // this ')' becomes the new wall
            }
        }
    }
    best as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regex_cases() {
        assert!(!is_match("aa", "a"));
        assert!(is_match("aa", "a*"));
        assert!(is_match("ab", ".*"));
        assert!(!is_match("mississippi", "mis*is*p*."));
        assert!(is_match("aab", "c*a*b"));
        assert!(is_match("", ".*"));
        assert!(!is_match("ab", ".*c"));
    }

    #[test]
    fn balloons_cases() {
        assert_eq!(max_coins(&[3, 1, 5, 8]), 167);
        assert_eq!(max_coins(&[1, 5]), 10);
        assert_eq!(max_coins(&[7]), 7);
        assert_eq!(max_coins(&[]), 0);
    }

    #[test]
    fn distinct_cases() {
        assert_eq!(num_distinct("rabbbit", "rabbit"), 3);
        assert_eq!(num_distinct("babgbag", "bag"), 5);
        assert_eq!(num_distinct("abc", "abcd"), 0);
        assert_eq!(num_distinct("anything", ""), 1);
    }

    #[test]
    fn valid_parens_cases() {
        assert_eq!(longest_valid_parentheses("(()"), 2);
        assert_eq!(longest_valid_parentheses(")()())"), 4);
        assert_eq!(longest_valid_parentheses(""), 0);
        assert_eq!(longest_valid_parentheses("()(())"), 6);
    }
}
