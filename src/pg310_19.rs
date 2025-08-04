use std::io::{self, Write};

struct CabService {
    taxi_no: String,
    name: String,
    d: u32,
}

impl CabService {
    fn new() -> Self {
        Self {
            taxi_no: String::from(""),
            name: String::from(""),
            d: 0,
        }
    }

    fn input(&mut self) {
        print!("Enter taxi no: ");
        io::stdout().flush().unwrap();
        let mut taxi_no = String::new();
        io::stdin()
            .read_line(&mut taxi_no)
            .expect("Failed to read line");
        self.taxi_no = taxi_no.trim().to_string();
        print!("Enter name of the passenger: ");
        io::stdout().flush().unwrap();
        let mut name = String::new();
        io::stdin()
            .read_line(&mut name)
            .expect("Failed to read line");
        self.name = name.trim().to_string();
        print!("Enter distance traveled (in km): ");
        io::stdout().flush().unwrap();
        let mut d = String::new();
        io::stdin().read_line(&mut d).expect("Failed to read line");
        self.d = d.trim().parse().unwrap_or_default();
    }

    fn calculate(&self) {
        let bill: u32;
        if self.d <= 1 {
            bill = 25;
        } else if self.d > 1 && self.d <= 5 {
            bill = 25 + (self.d - 1) * 30;
        } else if self.d > 5 && self.d <= 10 {
            bill = 25 + 120 + (self.d - 5) * 35;
        } else if self.d > 10 && self.d <= 20 {
            bill = 25 + 120 + 175 + (self.d - 10) * 40;
        } else {
            bill = 25 + 120 + 175 + 400 + (self.d - 20) * 40;
        }
        println!("Taxi no: {}", self.taxi_no);
        println!("Name: {}", self.name);
        println!("Distance: {}", self.d);
        println!("Bill: {}", bill);
    }
}

fn main() {
    let mut cab_service = CabService::new();
    cab_service.input();
    cab_service.calculate();
}
