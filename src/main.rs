use std::io;

fn main() {
    println!("Enter the Nth Fibonacci number to generate: ");

    // Create a new mutable string to store the user's input
    let mut index = String::new();

    // Read the user's input and put it into our index variable
    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    // Convert the string into an integer data type
    let index: usize = match index.trim().parse() {
        Ok(num) => num,
        Err(_) => return,
    };

    // Create a mutable vector to work with the sequence
    let mut fibonacci_numbers: Vec<u32> = Vec::new();

    // Initialize the first two numbers
    fibonacci_numbers.push(1);
    fibonacci_numbers.push(1);

    // Generate as many numbers as we need as push them to the vector
    for i  in 2..index + 1 {
        let next_number = fibonacci_numbers[i -1 ] + fibonacci_numbers[i-2];

        fibonacci_numbers.push(next_number);
    }

    // give the user the result
    println!("{}",fibonacci_numbers[index]);


}
