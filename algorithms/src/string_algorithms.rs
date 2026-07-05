//! STRING ALGORITHMS — KMP pattern matching & friends.

/// KMP (Knuth–Morris–Pratt) substring search in O(n + m).
/// Returns the start index of the first occurrence of `pattern` in `text`.
/// The trick: precompute, for each pattern prefix, the length of its
/// longest proper prefix that is also a suffix (the "failure function"),
/// so we never re-examine text characters after a mismatch.
pub fn kmp_find(text: &str, pattern: &str) -> Option<usize> {
    if pattern.is_empty() { return Some(0); }
    let t: Vec<char> = text.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    let fail = failure_function(&p);

    let mut k = 0; // chars of pattern currently matched
    for (i, &c) in t.iter().enumerate() {
        while k > 0 && p[k] != c {
            k = fail[k - 1]; // fall back — but never past matched prefix info
        }
        if p[k] == c { k += 1; }
        if k == p.len() {
            return Some(i + 1 - k); // full match ends at i
        }
    }
    None
}

/// fail[i] = length of the longest proper prefix of p[..=i]
/// that is also a suffix of p[..=i].
fn failure_function(p: &[char]) -> Vec<usize> {
    let mut fail = vec![0usize; p.len()];
    let mut k = 0;
    for i in 1..p.len() {
        while k > 0 && p[k] != p[i] { k = fail[k - 1]; }
        if p[k] == p[i] { k += 1; }
        fail[i] = k;
    }
    fail
}

/// Rabin–Karp: rolling-hash search. Average O(n + m).
/// Shown on bytes for simplicity; great for multi-pattern search.
pub fn rabin_karp(text: &str, pattern: &str) -> Option<usize> {
    let (t, p) = (text.as_bytes(), pattern.as_bytes());
    let (n, m) = (t.len(), p.len());
    if m == 0 { return Some(0); }
    if m > n { return None; }

    const BASE: u64 = 256;
    const MOD: u64 = 1_000_000_007;
    let mut pow = 1u64; // BASE^(m-1) % MOD, for removing the leading char
    for _ in 1..m { pow = pow * BASE % MOD; }

    let (mut hp, mut ht) = (0u64, 0u64);
    for i in 0..m {
        hp = (hp * BASE + p[i] as u64) % MOD;
        ht = (ht * BASE + t[i] as u64) % MOD;
    }
    for i in 0..=n - m {
        // hashes equal -> verify (guards against collisions)
        if hp == ht && &t[i..i + m] == p {
            return Some(i);
        }
        if i + m < n {
            // roll the window: drop t[i], add t[i+m]
            ht = ((ht + MOD - t[i] as u64 * pow % MOD) * BASE + t[i + m] as u64) % MOD;
        }
    }
    None
}

/// Is `s` a palindrome, considering alphanumerics only, case-insensitive?
pub fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    chars.iter().eq(chars.iter().rev())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kmp_matches() {
        assert_eq!(kmp_find("hello world", "world"), Some(6));
        assert_eq!(kmp_find("aaaaab", "aaab"), Some(2));
        assert_eq!(kmp_find("abc", "abcd"), None);
        assert_eq!(kmp_find("abc", ""), Some(0));
        // tricky self-overlapping pattern
        assert_eq!(kmp_find("ababcababcabd", "ababcabd"), Some(5));
    }

    #[test]
    fn rabin_karp_matches_kmp() {
        for (t, p) in [("hello world", "world"), ("aaaaab", "aaab"), ("abc", "xyz")] {
            assert_eq!(rabin_karp(t, p), kmp_find(t, p));
        }
    }

    #[test]
    fn palindromes() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
        assert!(!is_palindrome("race a car"));
        assert!(is_palindrome(""));
    }
}
