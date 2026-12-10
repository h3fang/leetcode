pub struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut map = HashMap::with_capacity(nums.len() * 2);
        for op in operations.into_iter().rev() {
            let y = map.get(&op[1]).copied().unwrap_or(op[1]);
            map.insert(op[0], y);
        }

        for x in &mut nums {
            *x = map.get(x).copied().unwrap_or(*x);
        }

        nums
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        assert_eq!(vec![3, 2, 7, 1], Solution::array_change(nums, operations));
    }

    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![1, 2];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![2, 1], vec![3, 2]];
        assert_eq!(vec![2, 1], Solution::array_change(nums, operations));
    }
}
