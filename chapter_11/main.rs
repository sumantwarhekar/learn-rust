use std::mem;
#[derive(Debug)]  
struct Rectangle<T, U> {
    width: T,
    height: U
}

struct Shuttle {
    name: String,
    crew_size: u8,
    propellant: f64
}

impl<T,U> Rectangle <T,U> {
    fn get_width(&self) -> &T {
        &self.width
    }
}

impl Rectangle<u8, u8> {
    fn get_perimeter(&self) ->u8 {
        2*(self.width + self.height)
    }
}

fn get_biggest<T: PartialOrd>(a: T, b:T) -> T{
    if a>b {
        a
    } else {
        b
    }
}

fn main() {
    let rect = Rectangle {
        width: 1u8,
        height: 3u8
    };

    let vehicle = Shuttle {
        name: String::from("Atlantis"),
        crew_size:7,
        propellant: 2348.123
    };

    println!("rect is {:?}", rect);
    println!("Width is {}", rect.get_width());
    println!("Perimeter is {}", rect.get_perimeter());
    println!("\nBiggest is {}", get_biggest(9.10,9.1));

    println!("\nVehicle size on stack: {} Bytes", mem::size_of_val(&vehicle));

    let boxed_vehicle: Box<Shuttle> = Box::new(vehicle);
    println!("\nBoxed Vehicle size on stack: {} Bytes", mem::size_of_val(&boxed_vehicle));
    println!("Boxed Vehicle size on stack: {} Bytes", mem::size_of_val(&*boxed_vehicle));
}