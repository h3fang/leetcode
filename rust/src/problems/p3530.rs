pub struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let mut pre = vec![0; n as usize];

        for e in edges {
            pre[e[1] as usize] |= 1 << e[0];
        }

        let m = 1 << n;
        let mut f = vec![-1; m];
        f[0] = 0;

        for s in 0..m - 1 {
            if f[s] < 0 {
                continue;
            }

            let i = s.count_ones() as i32;
            for (j, &p) in pre.iter().enumerate() {
                if (s >> j) & 1 == 0 && (s | p) == s {
                    let s1 = s | (1 << j);
                    f[s1] = f[s1].max(f[s] + score[j] * (i + 1));
                }
            }
        }

        f[m - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        let n: i32 = 2;
        let edges: Vec<Vec<i32>> = vec![vec![0, 1]];
        let score: Vec<i32> = vec![2, 3];
        assert_eq!(8, Solution::max_profit(n, edges, score));
    }

    #[test]
    fn case2() {
        let n: i32 = 3;
        let edges: Vec<Vec<i32>> = vec![vec![0, 1], vec![0, 2]];
        let score: Vec<i32> = vec![1, 6, 3];
        assert_eq!(25, Solution::max_profit(n, edges, score));
    }
}
