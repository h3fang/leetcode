pub struct Solution;

const BIAS: i32 = 999;

fn dfs(vis: &mut [Vec<Vec<bool>>], s1: &[u8], s2: &[u8], i: usize, j: usize, d: i32) -> bool {
    let (n, m) = (s1.len(), s2.len());

    if i == n && j == m {
        return d == 0;
    }
    if vis[i][j][(d + BIAS) as usize] {
        return false;
    }

    vis[i][j][(d + BIAS) as usize] = true;

    if i < n && s1[i].is_ascii_digit() {
        let mut x = 0;
        for (k, &c) in s1.iter().enumerate().skip(i) {
            if !c.is_ascii_digit() {
                break;
            }
            x = x * 10 + (c - b'0') as i32;
            if dfs(vis, s1, s2, k + 1, j, d + x) {
                return true;
            }
        }
        return false;
    }

    if j < m && s2[j].is_ascii_digit() {
        let mut x = 0;
        for (k, &c) in s2.iter().enumerate().skip(j) {
            if !c.is_ascii_digit() {
                break;
            }
            x = x * 10 + (c - b'0') as i32;
            if dfs(vis, s1, s2, i, k + 1, d - x) {
                return true;
            }
        }
        return false;
    }

    if d < 0 {
        return i < n && dfs(vis, s1, s2, i + 1, j, d + 1);
    }

    if d > 0 {
        return j < m && dfs(vis, s1, s2, i, j + 1, d - 1);
    }

    i < n && j < m && s1[i] == s2[j] && dfs(vis, s1, s2, i + 1, j + 1, 0)
}

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let (n, m) = (s1.len(), s2.len());
        let mut vis = vec![vec![vec![false; (BIAS * 2 + 1) as usize]; m + 1]; n + 1];

        dfs(&mut vis, s1.as_bytes(), s2.as_bytes(), 0, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let s1 = "internationalization".into();
        let s2 = "i18n".into();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn case2() {
        let s1 = "l123e".into();
        let s2 = "44".into();
        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn case3() {
        let s1 = "a5b".into();
        let s2 = "c5b".into();
        assert!(!Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn case4() {
        let s1 = "112s".into();
        let s2 = "g841".into();

        assert!(Solution::possibly_equals(s1, s2));
    }

    #[test]
    fn case5() {
        let s1 = "ab".into();
        let s2 = "a2".into();

        assert!(!Solution::possibly_equals(s1, s2));
    }
}
