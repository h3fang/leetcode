pub struct Solution;

fn solve(nums: &[i32]) -> i64 {
    let n = nums.len();
    let mut left = vec![0; n];
    let mut right = vec![n; n];

    let mut s = Vec::with_capacity(n);
    s.push(-1);

    for (i, &x) in nums.iter().enumerate() {
        while s.len() > 1 && nums[*s.last().unwrap() as usize] < x {
            let j = s.pop().unwrap();
            right[j as usize] = i;
        }
        left[i] = *s.last().unwrap();
        s.push(i as i32);
    }

    let mut ans = 0;

    for (i, &x) in nums.iter().enumerate() {
        ans += (i as i64 - left[i] as i64) * (right[i] as i64 - i as i64) * x as i64;
    }

    ans
}

impl Solution {
    pub fn sub_array_ranges(mut nums: Vec<i32>) -> i64 {
        let ans = solve(&nums);

        for x in nums.iter_mut() {
            *x = -*x;
        }

        ans + solve(&nums)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(4, Solution::sub_array_ranges(vec![1, 2, 3]));
    }

    #[test]
    fn case2() {
        assert_eq!(4, Solution::sub_array_ranges(vec![1, 3, 3]));
    }

    #[test]
    fn case3() {
        assert_eq!(59, Solution::sub_array_ranges(vec![4, -2, -3, 4, 1]));
    }
}
