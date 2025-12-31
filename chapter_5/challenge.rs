fn main() {
    let numbers = [1, 9, -2, 0, 23, 20, -7, 13, 37, 20, 56, -18, 20, 3];
    let mut max: i32;
    let mut min: i32;
    let mut mean: f64;

    /* YOUR CODE GOES HERE */
    max = numbers[0];
    min = numbers[0];
    let mut sum = 0;

    for element in numbers{
        sum += element;
        if element > max {
            max = element;
        }
        if element < min {
            min = element;
        }
    }

    mean = sum as f64 / numbers.len() as f64;

    let mut sum = 0.0;

    assert_eq!(max, 56);
    assert_eq!(min, -18);
    assert_eq!(mean, 12.5);
    println!("Tests passed!");
}
