use std::cmp::Ordering;

use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::{complete::i64, one_of},
    combinator::{all_consuming, map, opt},
    sequence::{preceded, terminated},
};

use crate::error::PuzzleError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sign {
    Positive,
    Negative,
}

impl Sign {
    fn val(&self) -> i64 {
        match self {
            Sign::Positive => 1,
            Sign::Negative => -1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Conditional {
    ordering: Ordering,
    cmp_to: i64,
}

impl Conditional {
    fn new(ordering: Ordering, cmp_to: i64) -> Self {
        Self { ordering, cmp_to }
    }

    fn eval(&self, to: i64) -> bool {
        match self.ordering {
            Ordering::Equal => to == self.cmp_to,
            Ordering::Greater => to > self.cmp_to,
            Ordering::Less => to < self.cmp_to,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Operation {
    acc_sign: Sign,
    scalar: i64,
    conditional: Option<Conditional>,
}

impl Operation {
    pub fn go(&self, acc: i64) -> i64 {
        if self.conditional.map(|cond| cond.eval(acc)).unwrap_or(true) {
            acc * self.acc_sign.val() + self.scalar
        } else {
            acc
        }
    }
}

impl TryFrom<String> for Operation {
    type Error = PuzzleError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        #[derive(Debug, PartialEq)]
        enum ParsedEqation {
            ScalarMinusAcc(i64),
            AccPlusScalar(i64),
        }

        impl ParsedEqation {
            /// Sign, scalar
            fn to_parts(self) -> (Sign, i64) {
                match self {
                    ParsedEqation::AccPlusScalar(val) => (Sign::Positive, val),
                    ParsedEqation::ScalarMinusAcc(val) => (Sign::Negative, val),
                }
            }
        }

        let mut parser = all_consuming((
            preceded(
                tag("acc = "),
                alt((
                    map(preceded(tag("acc + "), i64), ParsedEqation::AccPlusScalar),
                    map(
                        terminated(i64, tag(" - acc")),
                        ParsedEqation::ScalarMinusAcc,
                    ),
                )),
            ),
            opt(preceded(
                tag(" if acc "),
                (one_of("<>"), preceded(tag(" "), i64)),
            )),
        ));

        let (_, (eqn, cond_parts)) =
            parser
                .parse(value.as_str())
                .map_err(|e: nom::Err<nom::error::Error<&str>>| {
                    PuzzleError::InvalidInput(format!("Parse error: {e}"))
                })?;

        let (acc_sign, scalar) = eqn.to_parts();

        Ok(Operation {
            acc_sign,
            scalar,
            conditional: cond_parts.map(|(oper, cmp_to)| {
                let ordering = match oper {
                    '>' => Ordering::Greater,
                    '<' => Ordering::Less,
                    _ => unreachable!(),
                };
                Conditional::new(ordering, cmp_to)
            }),
        })
    }
}
