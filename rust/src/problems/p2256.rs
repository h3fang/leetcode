pub struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len() as i64;
        let total: i64 = nums.iter().map(|&x| i64::from(x)).sum();
        let (mut result, mut min, mut suf) = (n - 1, total / n, 0);

        for (i, &x) in nums.iter().enumerate().skip(1).rev() {
            let i = i as i64;
            suf += x as i64;
            let avg = ((total - suf) / i - suf / (n - i)).abs();
            if avg <= min {
                min = avg;
                result = i - 1;
            }
        }
        result as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            3,
            Solution::minimum_average_difference(vec![2, 5, 3, 9, 5, 3])
        );
    }

    #[test]
    fn case2() {
        assert_eq!(0, Solution::minimum_average_difference(vec![0]));
    }

    #[test]
    fn case4() {
        assert_eq!(2, Solution::minimum_average_difference(vec![4, 2, 0]));
    }
}
