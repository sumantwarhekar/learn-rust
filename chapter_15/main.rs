use std::fs;
use std::io;

fn main() {
    //panic!("Houston, we've had a problem.");

    let countdown = [5, 4, 3, 2, 1, 0];

    for count in countdown.iter() {
        println!{"T-minus {}", count};
        let x = 1 / count; // this won't end well
    }

    let contents = fs::read_to_string("the_ultimate_question.txt").expect("Nobody know the ultimate question!");
    println!("contents is: {:?}", contents);

    let result = fs::read_to_string("the_ultimate_question.txt");
    let contents = match result {
        Ok(message) => message,
        Err(error) => match error.kind() {
            io::ErrorKind::NotFound => String::from("File not found."),
            io::ErrorKind::PermissionDenied => String::from("Permission denied."),
            _ => panic!("Another type of error: {:?}", error)
        }
    };
    println!("contents is: {:?}", contents);


}
