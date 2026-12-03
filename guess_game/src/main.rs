use rand::RngExt;
use std::io;
use std::cmp::Ordering;
fn main() {
    println!("Guess The Number 1 to 100 ");
    let random_number : u32 = rand::rng().random_range(1..=100); //Inclusive
    //println!("Secret Number : {}",random_number);
    let mut count : u32 = 0;
    loop{
        count += 1;
        println!("Enter your input: ");
        let mut guess = String::new();

        io::stdin().read_line(&mut guess)
            .expect("Faild to read line");
            let guess: u32 = guess.trim().parse().expect("Enter a valid number");
            println!("You guessed : {}",guess);
        match guess.cmp(&random_number){
            Ordering::Less => println!("Too Small! "),
            Ordering::Greater => println!("Too Big! "),
            Ordering::Equal => {
                println!("You Win!");
                println!("You took {} guesses",count);
                break;
            }
        }
            
    }
}