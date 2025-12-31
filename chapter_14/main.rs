#[derive(Debug)]
enum Shape {
    Circle(f64), // radius
    Rectangle(f64, f64), // width, height
    Triangle(f64, f64, f64) // sides a, b, c
}

fn main() {
    let my_shape = Shape::Rectangle(1.2, 3.4);
    println!("my_shape is {:?}", my_shape);

    match my_shape {
        Shape::Circle(r) => println!("Circle with radius {}", r),
        Shape::Rectangle(w, h) => println!("{} x {} Rectangle", w, h),
        Shape::Triangle(a, b, c) => println!("Triangle with sides {}, {}, {}", a, b, c)
    }

    let my_number = 3u8;
    let result = match my_number {
        0 => "zero",
        _ => "one",
        2 => "two",
        3 => "three",
        _ => {
            println!("{} did not match", my_number);
            "something else"
        }
    };
    println!("result is {}", result);

    let countdown = [5,4,3,2,1];
    let number = countdown.get(0);
    let number = number.unwrap_or(&0) + 1;
    println!("\nNumber is {:?}", number); 

    let number2 = countdown.get(2);
    let number2 = match number2 {
        Some(number2) => number2 + 1,
        None => 0
    };
    println!("number is {:?}", number2);

    let number3 = None;
    if let Some(13) = number3 {
        println!("thirteen");
    }
}