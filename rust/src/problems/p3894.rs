pub struct Solution;

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        let ans = match timer {
            0 => "Green",
            30 => "Orange",
            x if x > 30 && x <= 90 => "Red",
            _ => "Invalid",
        };
        ans.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case1() {
        assert_eq!("Red", Solution::traffic_signal(60));
    }

    #[test]
    fn case2() {
        assert_eq!("Invalid", Solution::traffic_signal(5));
    }
}
