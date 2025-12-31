use std::io;
use rand::prelude::*;
use rand::thread_rng;

fn main(){
    let secret_number = rand::thread_rng().gen_range(1..101);

    println!("I'm thinking of a number between 1 to 100");
    println!("Guess the number:");

    loop{
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read the input");
        let guess: u32 = guess.trim().parse().expect("Failed to parse the guess");

        if guess > secret_number {
            println!("\n{} is too high! Guess lower", guess);
        } else if guess < secret_number {
            println!("\n{} is too low! Guess higher", guess);
        } else {
            println!("\nYou got it! The secret number is {}.", secret_number);
            break;
        }
    }
}