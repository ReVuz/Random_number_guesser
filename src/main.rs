use std::io;
use rand::Rng;

fn main() {
    
    let random_number = rand::rng().random_range(1..=100);
    let mut user_input = String::new();
    loop{
        println!("Enter a number between 1 to 100 or press q to quit:");

        user_input.clear();

        io::stdin().read_line(&mut user_input).expect("Some Error occured");
        let input = user_input.trim();
        if input == "q"{
            println!("Goodbye.");
            break;
        }
        else{
            let user_input : i32 = match input.parse(){
                Ok(num) => num,
                Err(_) => {
                    println!("Not a valid input");
                    continue;
                }
            };
            if !(1..=100).contains(&user_input) {
            println!("Please stick to numbers between 1 and 100!");
            continue;
            }
            else{
                if user_input > random_number{
                println!("Too Big!");
                }
                else if user_input < random_number{
                    println!("Too Small!");
                }
                else{
                    println!("You guessed it right!");
                    break;
                }
            }
        }
    }
}
