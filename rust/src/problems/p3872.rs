pub struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let (mut i, mut ans, mut pre_d, mut pre_start, mut pre_end) = (1, 0, 0, 0, -3);
        while i < n {
            let start = i as i32 - 1;
            let d = nums[i] - nums[i - 1];
            i += 1;
            while i < n && nums[i] - nums[i - 1] == d {
                i += 1;
            }

            if pre_d == d
                && pre_end + 2 == start
                && nums[start as usize] - nums[pre_end as usize] == d * 2
            {
                ans = ans.max(i as i32 - pre_start);
            } else if start > 1 && nums[start as usize] - nums[start as usize - 2] == d * 2 {
                if start > 2 && nums[start as usize - 2] - nums[start as usize - 3] == d {
                    ans = ans.max(i as i32 - start + 3);
                } else {
                    ans = ans.max(i as i32 - start + 2);
                }
            } else if i < n - 1 && nums[i + 1] - nums[i - 1] == d * 2 {
                ans = ans.max(i as i32 - start + 2);
            } else {
                ans = ans.max((i as i32 - start + 1).min(n as i32));
            }

            if i as i32 - start > 2 {
                pre_start = start;
                pre_end = i as i32 - 1;
                pre_d = d;
            }
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(5, Solution::longest_arithmetic(vec![9, 7, 5, 10, 1]));
    }

    #[test]
    fn case2() {
        assert_eq!(3, Solution::longest_arithmetic(vec![1, 2, 6, 7]));
    }
}
