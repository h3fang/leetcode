pub struct Solution;

impl Solution {
    pub fn replace_digits(mut s: String) -> String {
        let b = unsafe { s.as_bytes_mut() };
        for w in b.as_chunks_mut::<2>().0 {
            w[1] = w[0] + w[1] - b'0';
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!("abcdef", Solution::replace_digits("a1c1e1".to_string()));
    }

    #[test]
    fn case2() {
        assert_eq!(
            "abbdcfdhe",
            Solution::replace_digits("a1b2c3d4e".to_string())
        );
    }
}
