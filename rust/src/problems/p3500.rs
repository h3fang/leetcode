pub struct Solution;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let (n, k) = (nums.len(), i64::from(k));
        let mut s = vec![0_i64; n + 1];
        let mut c = vec![0_i64; n + 1];
        for i in 0..n {
            s[i + 1] = s[i] + i64::from(nums[i]);
            c[i + 1] = c[i] + i64::from(cost[i]);
        }

        let mut f = vec![i64::MAX; n + 1];
        f[0] = 0;
        for i in 1..=n {
            for j in 0..i {
                let val = f[j] + s[i] * (c[i] - c[j]) + k * (c[n] - c[j]);
                f[i] = f[i].min(val);
            }
        }
        f[n]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let nums: Vec<i32> = vec![3, 1, 4];
        let cost: Vec<i32> = vec![4, 6, 6];
        let k: i32 = 1;
        assert_eq!(110, Solution::minimum_cost(nums, cost, k));
    }

    #[test]
    fn case2() {
        let nums: Vec<i32> = vec![4, 8, 5, 1, 14, 2, 2, 12, 1];
        let cost: Vec<i32> = vec![7, 2, 8, 4, 2, 2, 1, 1, 2];
        let k: i32 = 7;
        assert_eq!(110, Solution::minimum_cost(nums, cost, k));
    }
}
