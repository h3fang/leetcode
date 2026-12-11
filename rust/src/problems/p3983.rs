pub struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let (m, n) = (s.len(), t.len());
        if m > n {
            return false;
        }

        let (s, t) = (s.as_bytes(), t.as_bytes());
        let (mut a, mut b) = (0, 0);

        for &c in t {
            b = (a + 1).max(b + usize::from(b < m && c == s[b]));
            a += usize::from(a < m && c == s[a]);
        }

        b >= m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert!(Solution::can_make_subsequence(
            "cat".to_string(),
            "chat".to_string()
        ));
    }

    #[test]
    fn case2() {
        assert!(!Solution::can_make_subsequence(
            "plane".to_string(),
            "apple".to_string()
        ));
    }
}
