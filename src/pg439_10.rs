use std::io::{self, Write};

struct EvenSeries {
    n: u32,
    s: f64,
    k: f64,
}

impl EvenSeries {
    fn new() -> EvenSeries {
        EvenSeries {
            n: 0,
            s: 0.0,
            k: 0.0,
        }
    }

    fn accept(&mut self) {
        print!("Enter number of terms: ");
        io::stdout().flush().unwrap();
        let mut n = String::new();
        io::stdin().read_line(&mut n).expect("Failed to read line");
        self.n = n.trim().parse().unwrap_or_default();
        print!("Enter the value of s where 2.0 < s < 7.0: ");
        io::stdout().flush().unwrap();
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read line");
        let s = s.trim().parse().unwrap_or_default();
        if s > 2.0 && s < 7.0 {
            self.s = s;
        } else {
            panic!("Invalid input for s");
        }
    }

    fn fact(x: u32) -> u32 {
        let mut f = 1;
        for i in 2..=x {
            f = f * i;
        }
        f
    }

    fn display(&mut self) {
        for i in 2..=self.n {
            let fact = EvenSeries::fact(i);
            self.k = (2 as f64).powi(i as i32) / fact as f64;
            if self.k >= self.s {
                println!("The least value of n = {}", i);
                println!("Sum of the even series = {}", self.k);
                break;
            }
        }
    }
}

fn main() {
    let mut es = EvenSeries::new();
    es.accept();
    es.display();
}
