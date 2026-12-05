use std::{collections::HashSet, str::FromStr};

use crate::{
    error::PuzzleError,
    puzzles::Day_05_Rhythmic_Factory::microwave::{Button, MicrowaveDisplay},
};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let [line] = input.as_slice() else {
        return Err(PuzzleError::InvalidInput(format!(
            "Expected 1 line of input, found {}",
            input.len()
        )));
    };

    let available_buttons: Vec<Button> = line
        .split_ascii_whitespace()
        .map(|button| button.parse())
        .collect::<Result<Vec<_>, _>>()?;

    let sum_all_reachable_numbers_in_three_presses: u64 =
        find_reachable_numbers(&available_buttons, 3)?
            .into_iter()
            .sum();

    println!(
        "Sum of all reachable numbers in three presses: {sum_all_reachable_numbers_in_three_presses}"
    );

    let sum_all_reachable_numbers_in_infinite_presses: u64 =
        find_reachable_numbers(&available_buttons, 9999)?
            .into_iter()
            .sum();

    println!(
        "Sum of all reachable numbers in infinite presses: {sum_all_reachable_numbers_in_infinite_presses}"
    );

    Ok(())
}

fn find_reachable_numbers(
    buttons: &Vec<Button>,
    max_presses: usize,
) -> Result<HashSet<u64>, PuzzleError> {
    let mut resolved_set = HashSet::new();
    let mut iterate_set = HashSet::new();
    let mut next_set = HashSet::new();

    resolved_set.insert(MicrowaveDisplay::new());
    iterate_set.insert(MicrowaveDisplay::new());

    for _push_no in 0..max_presses {
        for display in iterate_set.iter() {
            for button in buttons.iter() {
                let mut new_display = display.clone();
                new_display.push(button)?;

                if !resolved_set.contains(&new_display) && !iterate_set.contains(&new_display) {
                    next_set.insert(new_display);
                }
            }
        }

        resolved_set.extend(iterate_set.into_iter());
        iterate_set = next_set;
        next_set = HashSet::new();
    }

    resolved_set
        .union(&iterate_set)
        .map(|display| display.as_value())
        .collect::<Result<HashSet<_>, _>>()
}

#[cfg(test)]
mod tests {
    use super::Button;
    use super::*;

    #[test]
    fn test_find_reachable_numbers() {
        assert_eq!(
            find_reachable_numbers(&vec![], 0).unwrap(),
            HashSet::from([0])
        );
        assert_eq!(
            find_reachable_numbers(&vec![], 1).unwrap(),
            HashSet::from([0])
        );
        assert_eq!(
            find_reachable_numbers(&vec![Button::Digit(1)], 1).unwrap(),
            HashSet::from([0, 1])
        );
        assert_eq!(
            find_reachable_numbers(&vec![Button::Digit(1)], 2).unwrap(),
            HashSet::from([0, 1, 11])
        );
        // Provided example
        assert_eq!(
            find_reachable_numbers(
                &vec![
                    Button::Digit(9),
                    Button::MultiplyBy(9),
                    Button::DivBy(2),
                    Button::Translate(1, 9),
                    Button::ToOctal,
                    Button::Backspace,
                ],
                1
            )
            .unwrap(),
            HashSet::from([0, 9])
        );
        assert_eq!(
            find_reachable_numbers(
                &vec![
                    Button::Digit(9),
                    Button::MultiplyBy(9),
                    Button::DivBy(2),
                    Button::Translate(1, 9),
                    Button::ToOctal,
                    Button::Backspace,
                ],
                2
            )
            .unwrap(),
            HashSet::from([0, 4, 9, 11, 81, 99])
        );
        assert_eq!(
            find_reachable_numbers(
                &vec![
                    Button::Digit(9),
                    Button::MultiplyBy(9),
                    Button::DivBy(2),
                    Button::Translate(1, 9),
                    Button::ToOctal,
                    Button::Backspace,
                ],
                3
            )
            .unwrap(),
            HashSet::from([
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ])
        );
        // Second example
        assert_eq!(
            find_reachable_numbers(
                &vec![
                    Button::Digit(9),
                    Button::MultiplyBy(9),
                    Button::DivBy(2),
                    Button::Translate(1, 9),
                    Button::ToOctal,
                    Button::Backspace,
                ],
                999
            )
            .unwrap()
            .into_iter()
            .sum::<u64>(),
            35332647
        );
    }
}
