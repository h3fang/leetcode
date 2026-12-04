pub struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let n = s.len();
        let s = s.as_bytes();
        for (i, &a) in s.iter().enumerate().take(n.div_ceil(2)) {
            if a == s[n - i - 1] {
                return i as i32;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(1, Solution::first_matching_index("abcacbd".to_string()));
    }

    #[test]
    fn case2() {
        assert_eq!(1, Solution::first_matching_index("abc".to_string()));
    }

    #[test]
    fn case3() {
        assert_eq!(-1, Solution::first_matching_index("abcdab".to_string()));
    }
}
