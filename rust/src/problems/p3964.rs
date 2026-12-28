pub struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];

        for (i, v) in lights.into_iter().enumerate() {
            if v > 0 {
                diff[i.saturating_sub(v as usize)] += 1;
                diff[(i + v as usize + 1).min(n)] -= 1;
            }
        }

        let (mut ans, mut sum) = (0, 0);

        for i in 0..n {
            sum += diff[i];
            if sum == 0 {
                diff[(i + 3).min(n)] -= 1;
                sum += 1;
                ans += 1;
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
        assert_eq!(2, Solution::min_lights(vec![0, 0, 0, 0]));
    }

    #[test]
    fn case2() {
        assert_eq!(1, Solution::min_lights(vec![0, 0, 0, 2, 0]));
    }
}
