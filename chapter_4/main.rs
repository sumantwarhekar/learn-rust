fn main(){
    say_hello();
    let x = 4;
    let y= 9;
    give_addition(x,y);

    let result = square(27);
    println!("result is {}", result);
}

fn say_hello(){
    println!("Hello thorugh main function");
    say_number(18);
}

fn say_number(number:i32){
    println!("\nThe given number is {}", number);
}

fn give_addition(x:u8, y:u8){
    println!("\nThe addition of X and Y is {}",x+y);
}

fn square(x :i32) -> i32 {
    println!("\nSquaring the number {}",x);
    x*x
}