pub struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut s = 0u128;
        for b in bulbs {
            s ^= 1 << (b - 1);
        }

        let mut ans = Vec::with_capacity(100);
        let mut i = 1;
        while s > 0 {
            if s & 1 == 1 {
                ans.push(i);
            }
            i += 1;
            s >>= 1;
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(
            vec![20, 30],
            Solution::toggle_light_bulbs(vec![10, 30, 20, 10])
        );
    }

    #[test]
    fn case2() {
        assert_eq!(
            Vec::<i32>::new(),
            Solution::toggle_light_bulbs(vec![100, 100])
        );
    }
}
