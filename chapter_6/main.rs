fn main(){

    //Scope
    let planet = "Mars";
    if true {
        let planet = "Earth";
        println!("Planet is {}", planet);
    }
    println!("Planet is {}",planet);

    // String Data Type
    let mut message = String::from("Earth");
    println!("Old Messag: {}",message);

    message.push_str(" is home.");
    println!("New Message: {}",message);

    // Ownership
    let rocket_fuel = String::from("RP-1");
    let rocket_fuel = process_fuel(rocket_fuel);
    println!("Rocket fuel is {}", rocket_fuel);

    fn process_fuel(propellant:String) -> String{
        println!("Processing propellant {}...", propellant);
        propellant
    }
}