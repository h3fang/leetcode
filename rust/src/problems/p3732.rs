pub struct Solution;

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (mut max1, mut max2) = (0, 0);

        for x in nums {
            let x = i64::from(x.abs());
            if x > max1 {
                (max1, max2) = (x, max1);
            } else if x > max2 {
                max2 = x;
            }
        }

        max1 * max2 * 10_0000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(350_0000, Solution::max_product(vec![-5, 7, 0]));
    }

    #[test]
    fn case2() {
        assert_eq!(120_0000, Solution::max_product(vec![-4, -2, -1, -3]));
    }

    #[test]
    fn case3() {
        assert_eq!(0, Solution::max_product(vec![0, 10, 0]));
    }
}
