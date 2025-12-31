fn main(){
    let x = 3;
    let y = 5;
    if x==3 {
        println!("x is 3!");
    }

    if x>y{
        println!("X is greater than Y");
    } else {
        if x < y{
            println!("X is NOT greater than Y");
        } else {
            println!("X equals Y");
        }
    }

    if x>y{
        println!("X is greater than Y");
    } else if x < y{
        println!("X is NOT greater than Y");
    } else {
        println!("X equals Y");
    }


    let make_z_odd = true;
    let z;

    if make_z_odd {
        z =1;
    } else{
        z=2;
    }
    println!("Z is {}", z);

    let make_a_even = true;
    let a = if make_a_even {1} else {2};
    println!("A is {}",a);

    // Loop
    let mut count = 0;
    let result = loop{
        if count == 10 {
            break count*13;
        }
        count += 1;
        println!("Count is {}",count);
    };
    println!("Loop completed!");
    println!("Result is {}", result);

    // While
    while count <30 {
        count+=1;
        println!("While now is {}",count);
    }
    println!("\n");
    let mut index=0;
    let letters = ['a','b','c'];

    while index < letters.len() {
        println!("Letter is {}", letters[index]);
        index+=1;
    }

    let city = ['N','E','W','Y','O','R','K'];
    for item in city {
        println!("Current character is {}", item);
    }

    // Nested
    let mut matrix = [[1,2,3], [4,5,6], [7,8,9]];

    for row in matrix.iter_mut() {
        for column in row.iter_mut() {
            print!("{}\t", column);
        }
        println!();
    }
}