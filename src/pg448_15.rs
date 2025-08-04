use std::io::{self, Write};

struct Mixer {
    arr: Vec<i32>,
    n: usize,
}

impl Mixer {
    fn new(n: usize) -> Mixer {
        Mixer {
            arr: Vec::with_capacity(n),
            n: n,
        }
    }
    fn accept(&mut self) {
        println!(
            "Enter {} elements (must be in ascending order and no duplicates allowed)",
            self.n
        );
        io::stdout().flush().unwrap();
        for _ in 0..self.n {
            let mut num = String::new();
            io::stdin()
                .read_line(&mut num)
                .expect("Failed to read line");
            let num: i32 = num.trim().parse().unwrap_or_default();
            self.arr.push(num);
        }
    }

    fn mix(&self, a: &Mixer) -> Mixer {
        let mut new_vec: Vec<i32> = Vec::with_capacity(self.n + a.n);
        for i in 0..self.n {
            new_vec.push(self.arr[i]);
        }
        for i in 0..a.n {
            new_vec.push(a.arr[i]);
        }
        let len = new_vec.len();
        Mixer {
            arr: new_vec,
            n: len,
        }
    }

    fn display(&self) {
        println!("{:?}", self.arr);
        println!("{}", self.n);
    }
}

fn main() {
    print!("Enter size of array1: ");
    io::stdout().flush().unwrap();
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Failed to read line");
    let n: usize = n.trim().parse().unwrap_or_default();
    let mut mixer1 = Mixer::new(n);
    mixer1.accept();
    print!("Enter size of array2: ");
    io::stdout().flush().unwrap();
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Failed to read line");
    let n: usize = n.trim().parse().unwrap_or_default();
    let mut mixer2 = Mixer::new(n);
    mixer2.accept();
    mixer1.display();
    mixer2.display();
    let mixer3 = mixer1.mix(&mixer2);
    mixer3.display();
}
