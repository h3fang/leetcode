pub struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let (mut max1, mut max2) = (-1, -1);

        for b in s.bytes() {
            if b.is_ascii_digit() {
                let d = (b - b'0') as i32;
                if d > max1 {
                    (max1, max2) = (d, max1);
                } else if d < max1 && d > max2 {
                    max2 = d;
                }
            }
        }

        max2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(2, Solution::second_highest("dfa12321afd".to_string()));
    }

    #[test]
    fn case2() {
        assert_eq!(-1, Solution::second_highest("abc1111".to_string()));
    }
}
