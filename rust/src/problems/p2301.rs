pub struct Solution;

fn index(c: u8) -> usize {
    match c {
        b'a'..=b'z' => usize::from(c - b'a'),
        b'A'..=b'Z' => usize::from(c - b'A') + 26,
        b'0'..=b'9' => usize::from(c - b'0') + 52,
        _ => unreachable!(),
    }
}

impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut map = [0u64; 62];
        for e in mappings {
            map[index(e[0] as u8)] |= 1 << index(e[1] as u8);
        }

        let s = s.as_bytes();
        let sub = sub.as_bytes();
        let m = s.len();
        let n = sub.len();
        for j in 0..m - n + 1 {
            if s[j..j + n]
                .iter()
                .zip(sub)
                .all(|(&a, &b)| a == b || map[index(b)] & (1 << index(a)) > 0)
            {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let s = "fool3e7bar".into();
        let sub = "leet".into();
        let mappings = [["e", "3"], ["t", "7"], ["t", "8"]];
        let mappings = mappings
            .iter()
            .map(|m| m.iter().map(|e| e.as_bytes()[0] as char).collect())
            .collect();
        assert!(Solution::match_replacement(s, sub, mappings));
    }
}
