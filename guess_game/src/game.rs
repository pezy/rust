use rand::Rng;

pub struct GuessGame {
    pub secret_number: u32,
    pub guess_count: u32,
    pub max_guesses: u32,
}

pub enum GuessResult {
    TooLow,
    TooHigh,
    Correct,
}

impl GuessGame {
    pub fn new(max_guesses: u32) -> Self {
        let secret = rand::thread_rng().gen_range(1..=100);
        Self {
            secret_number: secret,
            guess_count: 0,
            max_guesses,
        }
    }

    pub fn make_guess(&mut self, guess: u32) -> GuessResult {
        self.guess_count += 1;
        if guess < self.secret_number {
            GuessResult::TooLow
        } else if guess > self.secret_number {
            GuessResult::TooHigh
        } else {
            GuessResult::Correct
        }
    }

    pub fn is_over(&self) -> bool {
        self.guess_count >= self.max_guesses
    }

    pub fn remaining_guesses(&self) -> u32 {
        self.max_guesses - self.guess_count
    }
}
