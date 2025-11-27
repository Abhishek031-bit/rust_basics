use std::io::{self, Write};

struct Rearrange {
    a: Vec<i32>,
    n: usize,
    pos1: i32,
    pos2: i32,
    item: i32,
}

impl Rearrange {
    fn new() -> Self {
        Rearrange {
            a: Vec::new(),
            n: 0,
            pos1: 0,
            pos2: 0,
            item: 0,
        }
    }

    fn enter(&mut self) {
        print!("Enter the size of the array: ");
        io::stdout().flush().unwrap();
        let mut size = String::new();
        io::stdin()
            .read_line(&mut size)
            .expect("Failed to read line");
        self.n = size.trim().parse().expect("Invalid input");

        self.a = vec![0; self.n];
        for i in 0..self.n {
            print!("Enter element {}: ", i + 1);
            io::stdout().flush().unwrap();
            let mut element = String::new();
            io::stdin()
                .read_line(&mut element)
                .expect("Failed to read line");
            self.a[i] = element.trim().parse().expect("Invalid input");
        }

        println!("{:?}", self.a);
    }

    fn insert(&mut self) {
        print!("Enter the index to be inserted: ");
        io::stdout().flush().unwrap();
        let mut idx = String::new();
        io::stdin()
            .read_line(&mut idx)
            .expect("Failed to read line");
        self.pos1 = idx.trim().parse().expect("Invalid input");
        if self.pos1 < 0 || self.pos1 >= self.n as i32 {
            println!("Invalid index");
            return;
        }

        print!("Enter the element to be inserted: ");
        io::stdout().flush().unwrap();
        let mut element = String::new();
        io::stdin()
            .read_line(&mut element)
            .expect("Failed to read line");
        self.item = element.trim().parse().expect("Invalid input");
        self.a.insert(self.pos1 as usize, self.item);
    }

    fn disp1(&mut self) {
        self.insert();
        println!("{:?}", self.a);
    }

    fn disp2(&mut self) {
        self.remove();
        println!("{:?}", self.a);
    }

    fn remove(&mut self) {
        print!("Enter index to be removed: ");
        io::stdout().flush().unwrap();
        let mut idx = String::new();
        io::stdin()
            .read_line(&mut idx)
            .expect("Failed to read line");
        self.pos2 = idx.trim().parse().expect("Invalid input");
        if self.pos2 < 0 || self.pos2 >= self.n as i32 {
            println!("Invalid index");
            return;
        }
        self.a.remove(self.pos2 as usize);
    }
}

fn main() {
    let mut rarr = Rearrange::new();
    rarr.enter();
    rarr.disp1();
    rarr.disp2();
}
