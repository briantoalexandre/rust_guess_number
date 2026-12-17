use std::io::{self,Write};
use rand::random_range;

fn input(print_value: &String, inp: &mut String) {
    print!("{}", print_value);
    io::stdout().flush().expect("Flush failed");
    io::stdin().read_line(inp).expect("Error");
}

fn start_game(chosen_number : &i8) {
    let mut user_input_original = String::new();
    let mut count = 0;
    println!("you found the number in {} tries", loop {
        input(&String::from("guess : "), &mut user_input_original);
        let user_input = if user_input_original.trim().is_empty() {
            50
        } else {
            user_input_original.trim().parse().unwrap_or(50)
        };
        //println!("value: {}", user_input);
        count+=1;
        if user_input == 5 {
            break &count;
        }
    });
}

fn main() {
    let n: i8 = random_range(0.0_f32..=100.0).floor() as i8;
    start_game(&n);


    
}
