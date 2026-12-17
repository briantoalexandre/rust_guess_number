use std::io::{self,Write};
use rand::random_range;

const START: f32 = 0.0;
const END: f32 = 100.0;

fn print_n_flush(print_value: &String) {
    print!("{}", print_value);
    io::stdout().flush().expect("Flush failed");
}

fn input(inp: &mut String) {
    io::stdin().read_line(inp).expect("Error");
}

fn input_with_context(print_value: &String, inp: &mut String) {
    print_n_flush(print_value);
    input(inp)
}

fn start_game(chosen_number : &i32) {
    let mut user_input: i32;
    let mut count = 0;
    let mut valid = true;
    println!("you found the number in {} tries", loop {
        let mut user_input_original : String = String::new();
        input_with_context(&String::from("guess : "), &mut user_input_original);
        if user_input_original.trim().is_empty() || user_input_original.trim().parse().unwrap_or(f32::NAN).is_nan() {
            continue;
        } 
        user_input = user_input_original.trim().parse().expect("You're not supposed to see this");
        if (START..=END).contains(&(user_input as f32)) {
            count+=1;
            if &user_input == chosen_number {
                break count;
            } else if &user_input < chosen_number {
                println!("The number is greater");
            } else {
                println!("The number is lower");
            }
            
        }
        
        
    });
}

fn main() {
    let n = random_range(START..=END).floor() as i32;
    start_game(&n);
}
