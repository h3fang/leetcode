pub struct Solution;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn lcm(a: i64, b: i64) -> i64 {
    a * b / gcd(a, b)
}

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (n, a, b, c) = (i64::from(n), i64::from(a), i64::from(b), i64::from(c));

        let lcm_ab = lcm(a, b);
        let lcm_ac = lcm(a, c);
        let lcm_bc = lcm(b, c);
        let lcm_abc = lcm(lcm_ab, c);

        let (mut l, mut r) = (0, a.min(b).min(c) * n);

        while l + 1 < r {
            let m = l.midpoint(r);
            let cnt = m / a + m / b + m / c - m / lcm_ab - m / lcm_bc - m / lcm_ac + m / lcm_abc;
            if cnt >= n {
                r = m;
            } else {
                l = m;
            }
        }

        r as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!(4, Solution::nth_ugly_number(3, 2, 3, 5));
    }

    #[test]
    fn case2() {
        assert_eq!(6, Solution::nth_ugly_number(4, 2, 3, 4));
    }

    #[test]
    fn case3() {
        assert_eq!(10, Solution::nth_ugly_number(5, 2, 11, 13));
    }
}
