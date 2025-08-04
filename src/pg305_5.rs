use std::io::{self, Write};

struct Triplet {
    a: u32,
    b: u32,
    c: u32,
}

impl Triplet {
    fn get_data(&mut self) {
        print!("Enter the first side: ");
        io::stdout().flush().unwrap();
        let mut a = String::new();
        io::stdin().read_line(&mut a).expect("Failed to read line");
        self.a = a.trim().parse().unwrap_or_default();
        print!("Enter the second side: ");
        io::stdout().flush().unwrap();
        let mut b = String::new();
        io::stdin().read_line(&mut b).expect("Failed to read line");
        self.b = b.trim().parse().unwrap_or_default();
        print!("Enter the third side: ");
        io::stdout().flush().unwrap();
        let mut c = String::new();
        io::stdin().read_line(&mut c).expect("Failed to read line");
        self.c = c.trim().parse().unwrap_or_default();
    }

    fn find_print(&self) {
        if (self.a.pow(2) + self.b.pow(2) == self.c.pow(2))
            || (self.b.pow(2) + self.c.pow(2) == self.a.pow(2))
            || (self.c.pow(2) + self.a.pow(2) == self.b.pow(2))
        {
            println!(
                "{}, {}, {} form pythagorean triplet",
                self.a, self.b, self.c
            );
        } else {
            println!(
                "{}, {}, {} do not form pythagorean triplet",
                self.a, self.b, self.c
            );
        }
    }
}

fn main() {
    let mut t = Triplet { a: 0, b: 0, c: 0 };
    t.get_data();
    t.find_print();
}
