use std::io::{self, Write};

struct Quad {
    a: f32,
    b: f32,
    c: f32,
    d: f32,
}

impl Quad {
    fn new(a: f32, b: f32, c: f32) -> Quad {
        Quad {
            a: a,
            b: b,
            c: c,
            d: 0.0,
        }
    }

    fn calculate(&mut self) {
        self.d = self.b.powi(2) - 4.0 * self.a * self.c;
        if self.d < 0.0 {
            println!("Roots not possible");
        } else {
            let x1 = (-self.b + self.d.sqrt()) / (2.0 * self.a);
            let x2 = (-self.b - self.d.sqrt()) / (2.0 * self.a);
            println!("Discriminant: {}", self.d);
            println!("Roots are {} and {}", x1, x2);
        }
    }
}

fn main() {
    print!("Enter the value of a: ");
    io::stdout().flush().unwrap();
    let mut a = String::new();
    io::stdin().read_line(&mut a).expect("Failed to read line");
    let a: f32 = a.trim().parse().unwrap_or_default();
    print!("Enter the value of b: ");
    io::stdout().flush().unwrap();
    let mut b = String::new();
    io::stdin().read_line(&mut b).expect("Failed to read line");
    let b: f32 = b.trim().parse().unwrap_or_default();
    print!("Enter the value of c: ");
    io::stdout().flush().unwrap();
    let mut c = String::new();
    io::stdin().read_line(&mut c).expect("Failed to read line");
    let c: f32 = c.trim().parse().unwrap_or_default();
    let mut quad = Quad::new(a, b, c);
    quad.calculate();
}
