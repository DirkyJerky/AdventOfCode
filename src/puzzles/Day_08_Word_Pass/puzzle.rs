use nom::{
    Parser,
    bytes::complete::{tag, take_while1},
    character::complete::{line_ending, usize},
    combinator::{all_consuming, opt},
    multi::many1,
    sequence::{preceded, terminated},
};

use crate::{error::PuzzleError, puzzles::Day_08_Word_Pass::password::PasswordBuilder};

pub struct Input {
    seed: String,
    start: usize,
    length: usize,
}

pub fn parse(input: Vec<String>) -> Result<Input, PuzzleError> {
    let joined = input.join("\n");
    let (_, (seed, start, length)) = all_consuming((
        terminated(
            preceded(
                tag("Seed: "),
                many1(take_while1(|c: char| c.is_ascii_lowercase())),
            ),
            line_ending,
        ),
        terminated(preceded(tag("Password start: "), usize), line_ending),
        terminated(preceded(tag("Password length: "), usize), opt(line_ending)),
    ))
    .parse(joined.as_str())
    .map_err(|err: nom::Err<nom::error::Error<&str>>| {
        PuzzleError::InvalidInput(format!("Parse error: {}", err.to_string()))
    })?;

    Ok(Input {
        seed: seed.join(""),
        start,
        length,
    })
}

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let Input {
        seed,
        start,
        length,
    } = parse(input)?;

    let password_builder = PasswordBuilder::new(seed);

    println!(
        "Password 1: {}",
        password_builder.get_string(start - 1, length)
    );

    println!(
        "Password 2: {}",
        password_builder.get_string(100000000000000 + start - 1, length)
    );

    Ok(())
}
