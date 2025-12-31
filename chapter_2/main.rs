fn main(){
    let mut x=10;
    println!("Value of x is {}",x);

    x=20;
    println!("Updated value of x is {}",x);

    let y : u8 = 255;
    println!("value of y is {}",y);

    let ya = 1231;

    let z : f64 = 12.3452424234424242432;
    println!("value of z is {}",z);

    let zb: f32 = 12.3452424234424242432;
    println!("value of zb is {}",zb);

    // Arithematic Operations
    let add = x + ya;
    println!("\nThe value of add is {}", add);

    let sub = x - ya;
    println!("The value of sub is {}", sub);

    let div = ya / x;
    println!("The value of div is {}", div);

    let mul = x * ya;
    println!("The value of mul is {}", mul);

    let rem = ya % x;
    println!("The value of rem is {}", rem);

    // Formatting print statements
    let aa = 10;
    let bb = 3.0;
    let cc = aa as f64 / (bb +1.0);
    println!("CC is {0:08.3} \nvalue of aa is {1}", cc,aa);

    // Bitwise Operations
    let value = 0b1111_0101;
    println!("\nvalue is {}", value);
    println!("value is {:08b}", value);

    let not_value = !value;
    println!("not_value is {}", not_value);

    let value = value & 0b1111_0111;
    println!("value in bits is {0:08b} and in decimal is {1}", value, value);

    // Boolean data type
    let a = true;
    let b = false;
    println!("\nNOT a is {}", !a);
    println!("a AND b is {}", a & b);
    println!("a OR b is {}", a|b);
    println!("a XOR b is {}", a^b);

    let c = (a^b) || (a&b);
    println!("value of c is {}", c);

    // Comparison Operators
    let d = 12;
    let e = 123;
    println!("\nd equal to e is {}", d==e);
    println!("d is not equal to e is {}", d!=e);
    println!("d is greater than e is {}", d>e);
    println!("d is less than e is {}", d<e);
    println!("d is greater than equals to e is {}", d>=e);
    println!("s is less than equals to e is {}", d<=e);

    // char data type
    let letter = 's';
    let number = '1';
    let finger = '\u{261D}';
    println!{"\n{}\n{}\n{}",letter,number,finger};
}