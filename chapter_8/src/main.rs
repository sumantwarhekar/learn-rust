use std::io;
use rand::prelude::*;
use rand::thread_rng;

fn main(){
    let mut buffer = String::new();
    println!("Enter a string:");
    io::stdin().read_line(&mut buffer);
    println!("Given string was: {}",buffer);

    let number : i32 = buffer.trim().parse().unwrap();
    println!("Given number + 1 equals to {}", number+1);

    let digit = rand::random::<f64>();
    println!("Random number is: {}", digit);

    let digit = thread_rng().gen_range(1..11);
    println!("Number is {}", digit);
}