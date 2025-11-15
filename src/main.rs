use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
	let input = io::stdin();
	let secret_number = rand::rng().random_range(1..=100);
	let mut tries = 0;

	loop {
		println!("Please input your guess:");
		tries += 1;

		let mut line = String::new();
		input.read_line(&mut line).expect("Failed to read line");

		let parsed: i32 = match line.trim().parse() {
			Err(_) => {
				println!("Please input a number");
				continue;
			}
			Ok(num) => num,
		};
		println!("You guessed: {}", parsed);

		match parsed.cmp(&secret_number) {
			Ordering::Less => println!("Too small"),
			Ordering::Greater => println!("Too big"),
			Ordering::Equal => {
				println!("You win! Tries: {}", tries);
				break;
			}
		}
		println!()
	}
}
