use std::io::{self, Write};

struct PrimeFactors {
    num: Vec<u32>,
    n: u8,
}

impl PrimeFactors {
    fn prime_factors() -> PrimeFactors {
        PrimeFactors {
            num: vec![0; 200],
            n: 0,
        }
    }
    fn read_size(&mut self, nx: u8) {
        self.n = nx;
    }
    fn get_numbers(&mut self) {
        for i in 0..self.n {
            print!("Enter a number: ");
            io::stdout().flush().unwrap();
            let mut num = String::new();
            io::stdin()
                .read_line(&mut num)
                .expect("Failed to read line");
            let num: u32 = num.trim().parse().unwrap_or_default();
            self.num[i as usize] = num;
        }
    }

    fn show_prime_fact(&self) {
        for idx in 0..self.n {
            let num = self.num[idx as usize];
            println!("Prime factors of {} is:-", num);
            let (mut i, mut n) = (2, num);
            while n > 1 {
                while n % i == 0 {
                    print!("{} ", i);
                    n /= i;
                }
                i += 1;
            }
            println!();
        }
    }
}

fn main() {
    let mut prime_factors = PrimeFactors::prime_factors();
    prime_factors.read_size(5);
    prime_factors.get_numbers();
    prime_factors.show_prime_fact();
}
