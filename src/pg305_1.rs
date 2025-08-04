use std::io::{self, Write};

struct Sort {
    arr: Vec<i32>,
}
impl Sort {
    fn input(&mut self) {
        println!("Enter 10 numbers");
        for _ in 0..10 {
            io::stdout().flush().unwrap();
            let mut num = String::new();
            io::stdin()
                .read_line(&mut num)
                .expect("Failed to read line");
            let num: i32 = num.trim().parse().unwrap_or_default();
            self.arr.push(num);
        }
    }
    fn arrange(&mut self) {
        let len = self.arr.len();
        for i in 0..len - 1 {
            let mut min_idx = i;
            for j in i + 1..len {
                if self.arr[j] < self.arr[min_idx] {
                    min_idx = j;
                }
            }
            self.arr.swap(i, min_idx);
        }
        println!("{:?}", self.arr);
    }
    fn search(&self, n: i32) {
        let len = self.arr.len();
        let mut left = 0;
        let mut right = len - 1;
        while left <= right {
            let mid = (left + right) / 2;
            if n == self.arr[mid] {
                println!("{} is at index {}", n, mid);
                return;
            }
            if n < self.arr[mid] {
                right = mid - 1;
            } else {
                left = mid + 1;
            }
        }
        println!("{} not found", n);
    }
}

fn main() {
    let mut s = Sort { arr: vec![] };
    s.input();
    s.arrange();
    print!("Enter number you want to search: ");
    io::stdout().flush().unwrap();
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Failed to read line");
    let n: i32 = n.trim().parse().unwrap_or_default();
    s.search(n);
}
