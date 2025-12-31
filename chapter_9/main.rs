use std::env;
use std::fs;
use std::io::prelude::*;

fn main(){                                                  // cargo run Moon 1969 --flag

    if env::args().len() <= 2 {
        println!("The program requires at least 2 arguments.");
        return;
    }

    for (index, argument) in env::args().enumerate() {
        println!("Argument {} is {}", index, argument);
    }

    let arg2 = env::args().nth(2).unwrap();
    println!("\nArg2 is {}",arg2);

    let file = fs::read_to_string("planets.txt").unwrap();
    println!("\nFile content is: \n{}", file);

    let mut count = 1;
    for line in file.lines() {
        println!("{}: {}",count, line);
        count+=1;
    }

    let file2 = fs::read("planets.txt").unwrap();
    println!("\nFile content is: \n{:?}", file2);

    let mut speech = String::new();
    speech.push_str("We choose to go to the Mars this decade.");
    speech.push_str("\nBe Good.");
    speech.push_str("\nSuperman! Superman! Superman!");
    speech.push_str("\nPlaying life dont know on which difficulty.");

    fs::write("speech.txt", speech);

    let mut file = fs::OpenOptions::new().append(true).open("planets.txt").unwrap();
    file.write(b"\nPluto");
}