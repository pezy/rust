use std::io;
mod game;
use game::*;

#[derive(Debug)]
pub enum InputError {
    NotANumber,
    IoError(std::io::Error)
}

fn read_guess() -> Result<u32, InputError> {
    let mut guess = String::new();
    io::stdin().read_line(&mut guess).map_err(InputError::IoError)?;
    guess.trim().parse::<u32>().map_err(|_| InputError::NotANumber)
}

fn main() {
    let mut game = GuessGame::new(5);
    println!("请猜一个 1~100 的数字");
    loop {
        match read_guess() {
            Ok(guess) => {
                println!("你猜的是: {}", guess);
                match game.make_guess(guess) {
                    GuessResult::TooLow => println!("太低了"),
                    GuessResult::TooHigh => println!("太高了"),
                    GuessResult::Correct => {
                        println!("恭喜你，猜对了！");
                        break;
                    }
                };
            },
            Err(err) => {
                println!("输入无效: {:?}", err);
                continue;
            }
        }

        if game.is_over() {
            println!("你已经猜了 {} 次，但没有猜中。正确答案是 {}", game.guess_count, game.secret_number);
            break;
        }
        println!("你还有 {} 次机会", game.remaining_guesses());
    }
    println!("一共猜了 {} 次", game.guess_count);
}
