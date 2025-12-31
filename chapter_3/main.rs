fn main(){
    //Arrays
    let mut letters = ['a','b','c','d','e'];
    let mut second_letter = letters[1];
    println!("Second letter in letters array is '{}'", second_letter);
    letters[1]='f';
    second_letter=letters[1];
    println!("New second letter in letters array is '{}'", second_letter);

    let mut numbers: [i32;5];
    numbers = [0;5];
    let index:usize = numbers.len();
    println!("\nFourth element in the array is {}",numbers[index-1]);

    // Multi Dimensional Arrays
    let parking_lot = [[1,2,3], 
                       [4,5,6]];

    let first = parking_lot[0][1];
    println!("\nThe number is {}",first);

    // Tuples
    let stuff = (10, 3.14, 'f', "New York");

    println!("\nThird item in the tuple is '{}'",stuff.2);

    let(a,b,c,d) = stuff;
    println!("\nD is {}",d);
}