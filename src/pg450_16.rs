use std::io::{self, Write};

struct Merger {
    n1: u64,
    n2: u64,
    merge_num: u64,
}

impl Merger {
    fn new() -> Merger {
        Merger {
            n1: 0,
            n2: 0,
            merge_num: 0,
        }
    }
    fn read_num(&mut self) {
        print!("Enter first number: ");
        io::stdout().flush().unwrap();
        let mut n1 = String::new();
        io::stdin().read_line(&mut n1).expect("Failed to read line");
        let n1: u64 = n1.trim().parse().unwrap_or_default();
        print!("Enter second number: ");
        io::stdout().flush().unwrap();
        let mut n2 = String::new();
        io::stdin().read_line(&mut n2).expect("Failed to read line");
        let n2: u64 = n2.trim().parse().unwrap_or_default();
        self.n1 = n1;
        self.n2 = n2;
    }

    fn join_num(&mut self) {
        let (mut temp_n2, mut digits_in_n2) = (self.n2, 0);
        while temp_n2 > 0 {
            digits_in_n2 += 1;
            temp_n2 /= 10;
        }
        self.merge_num = self.n1 * (10 as u64).pow(digits_in_n2) + self.n2;
    }

    fn show(&self) {
        println!("n1: {}", self.n1);
        println!("n2: {}", self.n2);
        println!("merge_num: {}", self.merge_num);
    }
}

fn main() {
    let mut merger = Merger::new();
    merger.read_num();
    merger.join_num();
    merger.show();
}
