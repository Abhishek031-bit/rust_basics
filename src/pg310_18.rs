use std::io::{self, Write};

struct Loan {
    time: u8,
    principal: f64,
    rate: f64,
    interest: f64,
    amt: f64,
}

impl Loan {
    fn get_data(&mut self) {
        print!("Enter principal: ");
        io::stdout().flush().unwrap();
        let mut principal = String::new();
        io::stdin()
            .read_line(&mut principal)
            .expect("Failed to read line");
        self.principal = principal.trim().parse().unwrap_or_default();

        print!("Enter time (in years): ");
        io::stdout().flush().unwrap();
        let mut time = String::new();
        io::stdin()
            .read_line(&mut time)
            .expect("Failed to read line");
        self.time = time.trim().parse().unwrap_or_default();
    }

    fn calculate(&mut self) {
        if self.time <= 5 {
            self.rate = 15.0;
        } else if self.time <= 10 {
            self.rate = 12.0;
        } else {
            self.rate = 10.0;
        }
        self.interest = self.principal * self.rate * (self.time as f64) / 100.0;
        self.amt = self.principal + self.interest;
    }

    fn display(&self) {
        println!("Principal: ${}", self.principal);
        println!("Rate: {}%", self.rate);
        println!("Time: {} years", self.time);
        println!("Interest: ${}", self.interest);
        println!("Amount: ${}", self.amt);
    }
}

fn main() {
    let mut loan = Loan {
        time: 0,
        principal: 0_f64,
        rate: 0_f64,
        interest: 0_f64,
        amt: 0_f64,
    };
    loan.get_data();
    loan.calculate();
    loan.display();
}
