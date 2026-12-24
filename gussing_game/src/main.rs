use std::io;
use rand::prelude::*;

fn main() {
    println!("Hello, world!");
    
    let secret_number = rand::rng().random_range(1..=100);
    println!("Please input your guess");
    
    let mut guess = String::new();
    io::stdin().read_line(&mut guess).expect("failed to read line");
    
    print!("you guessed: {guess}");
}
