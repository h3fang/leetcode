pub struct Solution;

pub struct Cashier {
    n: i32,
    discount: f64,
    prices: Vec<i32>,
    customers: i32,
}

impl Cashier {
    pub fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut map = vec![0; 201];
        for (p, c) in products.into_iter().zip(prices) {
            map[p as usize] = c;
        }
        Self {
            n,
            discount: 1.0 - discount as f64 / 100.0,
            prices: map,
            customers: 0,
        }
    }

    pub fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.customers += 1;
        let mut total = 0;
        for (p, m) in product.into_iter().zip(amount) {
            total += self.prices[p as usize] * m;
        }
        if self.customers % self.n == 0 {
            total as f64 * self.discount
        } else {
            total as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-5, "a = {a:.6}, b = {b:.6}");
    }

    #[test]
    fn case1() {
        let mut c = Cashier::new(
            3,
            50,
            vec![1, 2, 3, 4, 5, 6, 7],
            vec![100, 200, 300, 400, 300, 200, 100],
        );

        assert_close(500.0, c.get_bill(vec![1, 2], vec![1, 2]));
        assert_close(4000.0, c.get_bill(vec![3, 7], vec![10, 10]));
        assert_close(
            800.0,
            c.get_bill(vec![1, 2, 3, 4, 5, 6, 7], vec![1, 1, 1, 1, 1, 1, 1]),
        );
        assert_close(4000.0, c.get_bill(vec![4], vec![10]));
        assert_close(4000.0, c.get_bill(vec![7, 3], vec![10, 10]));
        assert_close(
            7350.0,
            c.get_bill(vec![7, 5, 3, 1, 6, 4, 2], vec![10, 10, 10, 9, 9, 9, 7]),
        );
        assert_close(2500.0, c.get_bill(vec![2, 3, 5], vec![5, 3, 2]));
    }
}
