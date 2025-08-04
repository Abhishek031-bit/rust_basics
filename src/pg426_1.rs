use std::io::{self, Write};

fn main() {
    let size: usize = 3;
    let mut matrix: Vec<Vec<i32>> = vec![vec![0; size]; size];
    println!("Enter {} elements", size * size);
    io::stdout().flush().unwrap();
    for i in 0..size {
        for j in 0..size {
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            let num: i32 = input.trim().parse().expect("Invalid input");
            matrix[i][j] = num;
        }
    }
    let (mut row_sum, mut col_sum) = (vec![0; size], vec![0; size]);
    for i in 0..size {
        for j in 0..size {
            row_sum[i] += matrix[i][j];
            col_sum[i] += matrix[j][i];
        }
    }
    for i in 0..size {
        for j in 0..size {
            print!("{:2} ", matrix[i][j]);
        }
        println!("| {:2}", row_sum[i]);
    }
    println!("{}", "-".repeat(size * size));
    for i in &col_sum {
        print!("{:2} ", i);
    }
}
