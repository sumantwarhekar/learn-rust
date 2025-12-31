#[derive(Debug)]
#[derive(Clone)]

struct Shuttle {
    name: String,
    crew_size: u8,
    propellant:f64
}

struct Color(u8, u8, u8); // RGB

struct Point(u8, u8, u8); // XYZ

impl Shuttle{
    fn get_name(&self) -> &str {
        &self.name
    }

    fn add_fuel(&mut self, gallons: f64){
        self.propellant += gallons;
    }

    fn new(name: &str) -> Shuttle {
        Shuttle{
            name: String::from(name),
            crew_size: 7,
            propellant: 6769.0
        }
    }
}

fn get_y (p: Point) -> u8 {
    p.1
}

fn main(){
    let mut vehicle = Shuttle::new("Endeavour");
    let mut vehicle2 = Shuttle::new("Destiny");

    let vehicle2 = Shuttle {
        ..vehicle.clone()
    };

    println!("Name is {}", vehicle.name);

    vehicle.crew_size = 9;
    println!("Vehicle is {:?}", vehicle);
    println!("Vehicle is {:?}", vehicle2);

    let vehicle_name = vehicle.get_name();
    println!("Vehicle name is {}",vehicle_name);

    println!("Current Propellant is {}", vehicle.propellant);
    vehicle.add_fuel(1000.0);
    println!("Updated Propellant is {}", vehicle.propellant);

    let red = Color(255, 0, 0);
    println!("First value is {}", red.0);

    let co_ord = Point(3,4,5);
    let y = get_y(co_ord);
    println!("Y is {}", y);
}