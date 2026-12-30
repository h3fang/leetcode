pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, mut k: i32) -> String {
        let n = arr.len();
        let mut m = HashMap::with_capacity(n);
        for s in &arr {
            *m.entry(s.as_str()).or_insert(0) += 1;
        }
        for s in &arr {
            if m.get(s.as_str()).is_some_and(|&c| c == 1) {
                k -= 1;
                if k == 0 {
                    return s.to_string();
                }
            }
        }
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let arr = ["d", "b", "c", "b", "c", "a"];
        let arr = arr.iter().map(|s| s.to_string()).collect();
        let k = 2;
        assert_eq!("a".to_string(), Solution::kth_distinct(arr, k));
    }

    #[test]
    fn case2() {
        let arr = ["aaa", "aa", "a"];
        let arr = arr.iter().map(|s| s.to_string()).collect();
        let k = 1;
        assert_eq!("aaa".to_string(), Solution::kth_distinct(arr, k));
    }

    #[test]
    fn case3() {
        let arr = ["a", "b", "a"];
        let arr = arr.iter().map(|s| s.to_string()).collect();
        let k = 3;
        assert_eq!("".to_string(), Solution::kth_distinct(arr, k));
    }
}
