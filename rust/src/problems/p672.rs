pub struct Solution;

use std::collections::HashSet;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let mask: u16 = (1 << n.min(6)) - 1;
        let flips = [
            0b111111 & mask,
            0b101010 & mask,
            0b010101 & mask,
            0b001001 & mask,
        ];
        let mut s = HashSet::with_capacity(mask as usize + 1);

        for i in 0..16u16 {
            let k = i.count_ones() as i32;

            if !(k <= presses && (presses - k) % 2 == 0) {
                continue;
            }

            let mut state = 0;
            for (j, &flip) in flips.iter().enumerate() {
                if (i >> j) & 1 == 1 {
                    state ^= flip;
                }
            }
            s.insert(state);
        }

        s.len() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(2, Solution::flip_lights(1, 1));
    }

    #[test]
    fn case2() {
        assert_eq!(3, Solution::flip_lights(2, 1));
    }

    #[test]
    fn case3() {
        assert_eq!(4, Solution::flip_lights(3, 1));
    }
}
