pub struct Solution;

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut s = s.as_str();
        for w in words {
            match s.strip_prefix(&w) {
                Some(r) => s = r,
                None => return false,
            }
            if s.is_empty() {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
            "apples".to_string(),
        ];
        assert!(Solution::is_prefix_string(s, words));
    }

    #[test]
    fn case2() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec![
            "apples".to_string(),
            "i".to_string(),
            "love".to_string(),
            "leetcode".to_string(),
        ];
        assert!(!Solution::is_prefix_string(s, words));
    }
}
