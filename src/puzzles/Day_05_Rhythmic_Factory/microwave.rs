use std::str::FromStr;

use crate::error::PuzzleError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Digit(u8),
    MultiplyBy(u8),
    DivBy(u8),
    Translate(u8, u8),
    ToOctal,
    Backspace,
}

impl FromStr for Button {
    type Err = PuzzleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars = s.chars().collect::<Vec<_>>();

        Ok(match chars.as_slice() {
            ['[', middle @ .., ']'] => match middle {
                [val @ '0'..='9'] => Button::Digit(val.to_digit(10).unwrap() as u8),
                ['*', val @ '0'..='9'] => Button::MultiplyBy(val.to_digit(10).unwrap() as u8),
                ['/', val @ '0'..='9'] => Button::DivBy(val.to_digit(10).unwrap() as u8),
                [from @ '0'..='9', '-', '>', to @ '0'..='9'] => Button::Translate(
                    from.to_digit(10).unwrap() as u8,
                    to.to_digit(10).unwrap() as u8,
                ),
                ['o', 'c', 't'] => Button::ToOctal,
                ['b', 'k', 's', 'p'] => Button::Backspace,
                _ => return Err(PuzzleError::InvalidInput(format!("Invalid button: {}", s))),
            },
            _ => return Err(PuzzleError::InvalidInput(format!("Invalid button: {}", s))),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MicrowaveDisplay {
    digits: Vec<u8>,
}

impl MicrowaveDisplay {
    pub fn new() -> Self {
        MicrowaveDisplay { digits: vec![0] }
    }

    pub fn as_value(&self) -> Result<u64, PuzzleError> {
        self.digits
            .iter()
            .fold(Some(0u64), |acc, val| {
                acc.and_then(|acc| acc.checked_mul(10).map(|v| v + u64::from(*val)))
            })
            .ok_or_else(|| {
                PuzzleError::InvalidInput("Integer overflow in value calculation".to_owned())
            })
    }

    pub fn set_from_value(&mut self, val: u64) {
        if val > 9999 {
            return;
        }
        self.digits = val
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap() as u8)
            .collect();
    }

    pub fn push(&mut self, button: &Button) -> Result<(), PuzzleError> {
        match button {
            Button::Digit(val) => {
                if self.digits.as_slice() == [0u8] {
                    self.digits.pop();
                }
                if self.digits.len() <= 3 {
                    self.digits.push(*val);
                }
            }
            Button::MultiplyBy(val) => {
                self.set_from_value(self.as_value()?.checked_mul(*val as u64).ok_or_else(|| {
                    PuzzleError::InvalidInput("Integer overflow in multiply calculation".to_owned())
                })?)
            }
            Button::DivBy(val) => self.set_from_value(
                self.as_value()?
                    .checked_div(*val as u64)
                    .ok_or_else(|| PuzzleError::InvalidInput("Divide by zero".to_owned()))?,
            ),
            Button::Translate(from, to) => {
                for digit in self.digits.as_mut_slice() {
                    if *digit == *from {
                        *digit = *to
                    }
                }
            }
            Button::ToOctal => {
                let octal_string = format!("{:o}", self.as_value()?);

                self.set_from_value(octal_string.parse().unwrap());
            }
            Button::Backspace => {
                if self.digits.as_slice() != [0u8] {
                    self.digits.pop();
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_good() {
        let button_sequence: [(Button, u64); _] = [
            (Button::Digit(0), 0),
            (Button::Digit(1), 1),
            (Button::Digit(2), 12),
            (Button::MultiplyBy(1), 12),
            (Button::MultiplyBy(2), 24),
            (Button::DivBy(2), 12),
            (Button::ToOctal, 14),
            (Button::MultiplyBy(2), 28),
            (Button::ToOctal, 34),
            (Button::Digit(5), 345),
            (Button::Backspace, 34),
            (Button::Backspace, 3),
            (Button::MultiplyBy(3), 9),
            (Button::DivBy(2), 4),
            (Button::Digit(2), 42),
            (Button::Digit(2), 422),
            (Button::Digit(2), 4222),
            (Button::Digit(2), 4222),
        ];

        let mut display = MicrowaveDisplay::new();
        assert_eq!(display.as_value().unwrap(), 0);

        for (button, expected_val) in button_sequence {
            display.push(&button).unwrap();
            assert_eq!(display.as_value().unwrap(), expected_val);
        }
    }
}
