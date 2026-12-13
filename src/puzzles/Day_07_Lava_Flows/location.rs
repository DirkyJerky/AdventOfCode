use std::collections::{HashMap, HashSet};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, isize, usize},
    combinator::all_consuming,
    sequence::separated_pair,
};

use crate::error::PuzzleError;

/// A specified location, which will be tied to a single name ID
#[derive(Debug, Clone, Copy)]
pub enum LocationSpecification<'a> {
    /// The exact location
    At { id: &'a str, x: usize, y: usize },
    /// Relative to a different named location
    RelativeTo {
        id: &'a str,
        relative_to: &'a str,
        x_diff: isize,
        y_diff: isize,
    },
    /// Exactly between two named locations
    Between {
        id: &'a str,
        between_1: &'a str,
        between_2: &'a str,
    },
}

pub enum ResolutionResult<'a> {
    Defer,
    SolvedFor(&'a str, (usize, usize)),
    Resolved,
}

impl<'a> LocationSpecification<'a> {
    fn locations(&self) -> Vec<&'a str> {
        match self {
            LocationSpecification::At { id, .. } => vec![id],
            LocationSpecification::RelativeTo {
                id, relative_to, ..
            } => vec![id, relative_to],
            LocationSpecification::Between {
                id,
                between_1,
                between_2,
                ..
            } => vec![id, between_1, between_2],
        }
    }

    /// Resolve a location specification into its absolute form, when given its two resolved dependencies
    /// Returns Ok(()) and sets `self` to the resolve version, if the following hold
    /// - `self` is already resolved
    /// - `self` is "Relative To", the correct single dependency is provided, and the resulting coordinate values fit in (usize)
    /// - `self` is "Between", the correct pair of dependencies are provided, and the corresponding midpoint exists and is valid.
    ///
    /// Otherwise, returns `Err(...)`
    fn resolve(
        &self,
        dependencies: &HashMap<&'a str, (usize, usize)>,
    ) -> Result<ResolutionResult<'a>, PuzzleError> {
        let res = match self {
            LocationSpecification::At { id, x, y } => match dependencies.get(id) {
                Some((x_dep, y_dep)) => {
                    if x != x_dep || y != y_dep {
                        Err(PuzzleError::UnexpectedSituation(
                            "Incongruent dependency state".to_owned(),
                        ))
                    } else {
                        Ok(ResolutionResult::Resolved)
                    }
                }
                None => Ok(ResolutionResult::SolvedFor(id, (*x, *y))),
            },
            LocationSpecification::RelativeTo {
                id,
                relative_to,
                x_diff,
                y_diff,
            } => {
                let self_lookup = dependencies.get(id);
                let relative_lookup = dependencies.get(relative_to);

                match (self_lookup, relative_lookup) {
                    (Some(self_coords), Some(relative_coords)) => {
                        if relative_coords.0.checked_add_signed(*x_diff) != Some(self_coords.0) {
                            return Err(PuzzleError::UnexpectedSituation(
                                "Incongruent dependency state".to_owned(),
                            ));
                        }

                        Ok(ResolutionResult::Resolved)
                    }
                    (None, Some(relative_coords)) => {
                        let x_id =
                            relative_coords
                                .0
                                .checked_add_signed(*x_diff)
                                .ok_or_else(|| {
                                    PuzzleError::UnexpectedSituation("Overflow".to_owned())
                                })?;
                        let y_id =
                            relative_coords
                                .1
                                .checked_add_signed(*y_diff)
                                .ok_or_else(|| {
                                    PuzzleError::UnexpectedSituation("Overflow".to_owned())
                                })?;

                        Ok(ResolutionResult::SolvedFor(id, (x_id, y_id)))
                    }
                    (Some(self_coords), None) => {
                        let x_relative =
                            self_coords.0.checked_sub_signed(*x_diff).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;
                        let y_relative =
                            self_coords.1.checked_sub_signed(*y_diff).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        Ok(ResolutionResult::SolvedFor(
                            relative_to,
                            (x_relative, y_relative),
                        ))
                    }
                    (None, None) => Ok(ResolutionResult::Defer),
                }
            }
            LocationSpecification::Between {
                id,
                between_1,
                between_2,
            } => {
                let self_lookup = dependencies.get(id);
                let between_1_lookup = dependencies.get(between_1);
                let between_2_lookup = dependencies.get(between_2);

                match (self_lookup, between_1_lookup, between_2_lookup) {
                    (Some(self_coords), Some(between_1_coords), Some(between_2_coords)) => {
                        if between_1_coords.0 % 2 != between_2_coords.0 % 2 {
                            Err(PuzzleError::UnexpectedSituation(
                                "X coords not of same parity".to_owned(),
                            ))
                        } else if between_1_coords.1 % 2 != between_2_coords.1 % 2 {
                            Err(PuzzleError::UnexpectedSituation(
                                "Y coords not of same parity".to_owned(),
                            ))
                        } else if between_1_coords.0.midpoint(between_2_coords.0) != self_coords.0 {
                            Err(PuzzleError::UnexpectedSituation(
                                "Incongruent dependency state".to_owned(),
                            ))
                        } else if between_1_coords.1.midpoint(between_2_coords.1) != self_coords.1 {
                            Err(PuzzleError::UnexpectedSituation(
                                "Incongruent dependency state".to_owned(),
                            ))
                        } else {
                            Ok(ResolutionResult::Resolved)
                        }
                    }
                    (Some(self_coords), Some(between_1_coords), None) => {
                        let diff_x = between_1_coords
                            .0
                            .checked_signed_diff(self_coords.0)
                            .ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;
                        let diff_y = between_1_coords
                            .1
                            .checked_signed_diff(self_coords.1)
                            .ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        let coord_2_x =
                            self_coords.0.checked_sub_signed(diff_x).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        let coord_2_y =
                            self_coords.1.checked_sub_signed(diff_y).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        Ok(ResolutionResult::SolvedFor(
                            between_2,
                            (coord_2_x, coord_2_y),
                        ))
                    }
                    (Some(self_coords), None, Some(between_2_coords)) => {
                        let diff_x = between_2_coords
                            .0
                            .checked_signed_diff(self_coords.0)
                            .ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;
                        let diff_y = between_2_coords
                            .1
                            .checked_signed_diff(self_coords.1)
                            .ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        let coord_1_x =
                            self_coords.0.checked_sub_signed(diff_x).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        let coord_1_y =
                            self_coords.1.checked_sub_signed(diff_y).ok_or_else(|| {
                                PuzzleError::UnexpectedSituation("Overflow".to_owned())
                            })?;

                        Ok(ResolutionResult::SolvedFor(
                            between_1,
                            (coord_1_x, coord_1_y),
                        ))
                    }
                    (None, Some(between_1_coords), Some(between_2_coords)) => {
                        if between_1_coords.0 % 2 != between_2_coords.0 % 2 {
                            Err(PuzzleError::UnexpectedSituation(format!(
                                "X coords not of same parity. {} {} ",
                                between_1_coords.0, between_2_coords.0,
                            )))
                        } else if between_1_coords.1 % 2 != between_2_coords.1 % 2 {
                            Err(PuzzleError::UnexpectedSituation(format!(
                                "Y coords not of same parity. {} {} ",
                                between_1_coords.1, between_2_coords.1
                            )))
                        } else {
                            let self_x = between_1_coords.0.midpoint(between_2_coords.0);
                            let self_y = between_1_coords.1.midpoint(between_2_coords.1);
                            Ok(ResolutionResult::SolvedFor(*id, (self_x, self_y)))
                        }
                    }
                    (_, _, _) => Ok(ResolutionResult::Defer),
                }
            }
        };

        res.map_err(|err| {
            let msg = match err {
                PuzzleError::UnexpectedSituation(msg) => msg,
                _ => unreachable!(),
            };
            PuzzleError::UnexpectedSituation(format!("{msg} -- {:?}", self))
        })
    }
}

fn parse_location<'a>(input: &'a str) -> IResult<&'a str, LocationSpecification<'a>> {
    let parse_location_at = all_consuming(
        (
            alpha1::<&str, nom::error::Error<&str>>,
            tag(" is at "),
            separated_pair(usize, char(','), usize),
        )
            .map(|(id, _, (x, y))| LocationSpecification::At { id, x, y }),
    );
    let parse_location_relative_to = all_consuming(
        (
            alpha1::<&str, nom::error::Error<&str>>,
            tag(" is "),
            separated_pair(isize, char(','), isize),
            tag(" from "),
            alpha1::<&str, nom::error::Error<&str>>,
        )
            .map(|(id, _, (x_diff, y_diff), _, relative_to)| {
                LocationSpecification::RelativeTo {
                    id,
                    relative_to,
                    x_diff,
                    y_diff,
                }
            }),
    );
    let parse_location_between = all_consuming(
        (
            alpha1::<&str, nom::error::Error<&str>>,
            tag(" is between "),
            alpha1::<&str, nom::error::Error<&str>>,
            tag(" and "),
            alpha1::<&str, nom::error::Error<&str>>,
        )
            .map(
                |(id, _, between_1, _, between_2)| LocationSpecification::Between {
                    id,
                    between_1,
                    between_2,
                },
            ),
    );

    alt((
        parse_location_at,
        parse_location_relative_to,
        parse_location_between,
    ))
    .parse(input)
}

impl<'a> LocationSpecification<'a> {
    pub fn parse(s: &'a str) -> Result<Self, PuzzleError> {
        let (_, location) =
            parse_location(s).map_err(|err| PuzzleError::InvalidInput(format!("{}", err)))?;

        Ok(location)
    }
}

pub struct LocationMap<'a> {
    resolved_locations: HashMap<&'a str, (usize, usize)>,
    unresolved_specifications: Vec<LocationSpecification<'a>>,
    known_locations: HashSet<&'a str>,
}

pub struct ResolutionState {
    total_resolved: usize,
    total_unresolved: usize,
}

impl ResolutionState {
    pub fn is_finished(&self) -> bool {
        self.total_unresolved == 0
    }
}

impl<'a> LocationMap<'a> {
    pub fn new(values: Vec<LocationSpecification<'a>>) -> Self {
        let mut known_locations = HashSet::new();

        for spec in values.iter() {
            known_locations.extend(spec.locations().iter())
        }

        Self {
            resolved_locations: HashMap::new(),
            unresolved_specifications: values,
            known_locations,
        }
    }

    pub fn state(&self) -> ResolutionState {
        ResolutionState {
            total_resolved: self.resolved_locations.len(),
            total_unresolved: self.known_locations.len() - self.resolved_locations.len(),
        }
    }

    fn resolution_pass(&mut self) -> Result<usize, PuzzleError> {
        let mut index = 0;
        let mut newly_resolved = 0;

        while index < self.unresolved_specifications.len() {
            let result = self.unresolved_specifications[index].resolve(&self.resolved_locations)?;

            match result {
                ResolutionResult::Defer => {
                    index += 1;
                }
                ResolutionResult::Resolved => {
                    self.unresolved_specifications.remove(index);
                    newly_resolved += 1;
                }
                ResolutionResult::SolvedFor(id, coordinates) => {
                    self.resolved_locations.insert(id, coordinates);
                    // dbg!("Resolved {} at {:?}", id, coordinates);
                    self.unresolved_specifications.remove(index);
                    newly_resolved += 1;
                }
            }
        }

        Ok(newly_resolved)
    }

    pub fn resolve(&mut self) -> Result<ResolutionState, PuzzleError> {
        let mut resolutions = vec![];

        loop {
            let resolved = self.resolution_pass()?;

            if resolved > 0 {
                resolutions.push(resolved);
            } else {
                break;
            }
        }

        let state = self.state();

        if state.total_unresolved > 0 {
            // dbg!(
            //     "Resolution counts: {:?}",
            //     state.total_unresolved,
            //     resolutions
            // );
        }

        Ok(self.state())
    }

    pub fn get(&self, id: &'a str) -> Option<(usize, usize)> {
        self.resolved_locations.get(id).copied()
    }
}
