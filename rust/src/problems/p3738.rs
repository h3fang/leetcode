pub struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut i, mut ans, mut pre) = (0, 0, 0);

        while i < n {
            let j = i;
            i += 1;
            while i < n && nums[i - 1] <= nums[i] {
                i += 1;
            }

            if i - j > 1 && j - pre > 1 && (nums[j - 2] <= nums[j] || nums[j - 1] <= nums[j + 1]) {
                ans = ans.max(i - pre);
            } else {
                ans = ans.max(n.min(i - j + 1));
            }

            pre = j;
        }

        ans as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(4, Solution::longest_subarray(vec![1, 2, 3, 1, 2]));
    }

    #[test]
    fn case2() {
        assert_eq!(5, Solution::longest_subarray(vec![2, 2, 2, 2, 2]));
    }
}
