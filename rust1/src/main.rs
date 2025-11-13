// Day1 agenda is getting to know Rust - variables, conditionals, loops, functions and Declaring Strings

fn main() {
    // declaring variable
    let x = 11;


    // if else
    if x == 11 {
        println!("x is 11")
    } else {
        println!("Who Cares!")
    }


    // mutable variables [can change based on the need]
    let mut y = 10;     
    println!("First y was: {}", y);

    y = 12;        // value changed from 10 to 12
    println!("Now y is: {}", y); 
    

    // for loop
    for i in 1..11 {
        print!("{} ", i);
    }
    print!("\n");


    // function calling [sum-of-digits]
    sum_of_digits(123);


    // Declaring Strings
    let my_name = String::from("Tanmay Khanna");
    println!("{}", my_name);


}


// Creating a function [Sum of digits]
fn sum_of_digits(num: i32) {
    let mut sum = 0;
    let mut num1 = num;

    while num1 != 0 {
        let r = num1 % 10;
        sum += r;
        num1 /= 10;
    }

    println!("{}", sum);
}
