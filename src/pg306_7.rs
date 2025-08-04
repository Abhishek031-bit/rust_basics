use std::io::{self, Write};

struct Stat {
    a: Vec<i32>,
    m: f32,
    sd: f32,
}

impl Stat {
    fn new(a: Vec<i32>) -> Stat {
        Stat {
            a: a,
            m: 0.0,
            sd: 0.0,
        }
    }

    fn mean(&mut self) {
        self.m = self.a.iter().sum::<i32>() as f32 / self.a.len() as f32;
        println!("Mean: {}", self.m);
    }

    fn dev(&mut self) {
        for i in 0..self.a.len() {
            self.sd = self.m - self.a[i] as f32;
            println!("{}", self.sd);
        }
    }
}

fn main() {
    let mut a: Vec<i32> = vec![];
    println!("Enter 10 numbers: ");
    for _ in 0..10 {
        io::stdout().flush().unwrap();
        let mut n = String::new();
        io::stdin().read_line(&mut n).expect("Failed to read line");
        let n = n.trim().parse().unwrap_or_default();
        a.push(n);
    }
    let mut stat = Stat::new(a);
    stat.mean();
    stat.dev();
}
