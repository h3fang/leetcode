pub struct Solution {
    bad: i32,
}

impl Solution {
    #[allow(non_snake_case)]
    fn isBadVersion(&self, versions: i32) -> bool {
        versions >= self.bad
    }
}

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let (mut l, mut r) = (0, n);
        while l + 1 < r {
            let v = l.midpoint(r);
            if self.isBadVersion(v) {
                r = v;
            } else {
                l = v;
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let bad = 4;
        let s = Solution { bad };
        assert_eq!(bad, s.first_bad_version(5));
    }

    #[test]
    fn case2() {
        let bad = 1;
        let s = Solution { bad };
        assert_eq!(bad, s.first_bad_version(1));
    }

    #[test]
    fn case3() {
        let bad = 1702766719;
        let s = Solution { bad };
        assert_eq!(bad, s.first_bad_version(2126753390));
    }
}
