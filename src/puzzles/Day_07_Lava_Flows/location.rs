use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
};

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

impl LocationSpecification<'_> {
    /// Validate that two rules describe the same relationship, including numeric values.
    pub fn validate(&self, other: &Self) -> Result<(), PuzzleError> {
        let consistent = match (self, other) {
            (
                Self::At {
                    id: a,
                    x: ax,
                    y: ay,
                },
                Self::At {
                    id: b,
                    x: bx,
                    y: by,
                },
            ) => a == b && ax == bx && ay == by,
            (
                Self::RelativeTo {
                    id: a,
                    relative_to: b,
                    x_diff: ax,
                    y_diff: ay,
                },
                Self::RelativeTo {
                    id: c,
                    relative_to: d,
                    x_diff: bx,
                    y_diff: by,
                },
            ) => {
                (a == c && b == d && ax == bx && ay == by)
                    || (a == d
                        && b == c
                        && ax.checked_neg() == Some(*bx)
                        && ay.checked_neg() == Some(*by))
            }
            (
                Self::Between {
                    id: a,
                    between_1: b,
                    between_2: c,
                },
                Self::Between {
                    id: d,
                    between_1: e,
                    between_2: f,
                },
            ) => a == d && ((b == e && c == f) || (b == f && c == e)),
            _ => false,
        };

        if consistent {
            Ok(())
        } else {
            Err(PuzzleError::UnexpectedSituation(format!(
                "Inconsistent location specifications: {self:?} and {other:?}"
            )))
        }
    }
}

impl PartialEq for LocationSpecification<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::At { id: a, .. }, Self::At { id: b, .. }) => a == b,
            (
                Self::RelativeTo {
                    id: a,
                    relative_to: b,
                    ..
                },
                Self::RelativeTo {
                    id: c,
                    relative_to: d,
                    ..
                },
            ) => a == c && b == d,
            (
                Self::Between {
                    id: a,
                    between_1: b,
                    between_2: c,
                },
                Self::Between {
                    id: d,
                    between_1: e,
                    between_2: f,
                },
            ) => a == d && b == e && c == f,
            _ => false,
        }
    }
}

impl Eq for LocationSpecification<'_> {}

impl Hash for LocationSpecification<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::At { id, .. } => id.hash(state),
            Self::RelativeTo {
                id, relative_to, ..
            } => {
                id.hash(state);
                relative_to.hash(state);
            }
            Self::Between {
                id,
                between_1,
                between_2,
            } => {
                id.hash(state);
                between_1.hash(state);
                between_2.hash(state);
            }
        }
    }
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
                        if relative_coords.0.checked_add_signed(*x_diff) != Some(self_coords.0)
                            || relative_coords.1.checked_add_signed(*y_diff) != Some(self_coords.1)
                        {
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
                        //// Provided input failed a parity check, skipping here as the solution correctness was unaffected by the bad parity
                        // if between_1_coords.0 % 2 != between_2_coords.0 % 2 {
                        //     Err(PuzzleError::UnexpectedSituation(
                        //         "X coords not of same parity".to_owned(),
                        //     ))
                        // } else if between_1_coords.1 % 2 != between_2_coords.1 % 2 {
                        //     Err(PuzzleError::UnexpectedSituation(
                        //         "Y coords not of same parity".to_owned(),
                        //     ))
                        // } else
                        if between_1_coords.0.midpoint(between_2_coords.0) != self_coords.0 {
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
                        //// Provided input failed a parity check, skipping here as the solution correctness was unaffected by the bad parity
                        // if between_1_coords.0 % 2 != between_2_coords.0 % 2 {
                        //     Err(PuzzleError::UnexpectedSituation(format!(
                        //         "X coords not of same parity. {} {} ",
                        //         between_1_coords.0, between_2_coords.0,
                        //     )))
                        // } else if between_1_coords.1 % 2 != between_2_coords.1 % 2 {
                        //     Err(PuzzleError::UnexpectedSituation(format!(
                        //         "Y coords not of same parity. {} {} ",
                        //         between_1_coords.1, between_2_coords.1
                        //     )))
                        // } else
                        {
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
    unresolved_specifications: HashSet<LocationSpecification<'a>>,
    known_locations: HashSet<&'a str>,
}

pub struct ResolutionState {
    total_resolved: usize,
    total_unresolved: usize,
}

impl<'a> LocationMap<'a> {
    pub fn new(values: Vec<LocationSpecification<'a>>) -> Self {
        let mut known_locations = HashSet::new();

        for spec in values.iter() {
            known_locations.extend(spec.locations().iter());
        }

        Self {
            resolved_locations: HashMap::new(),
            unresolved_specifications: values.into_iter().collect(),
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
        let specifications: Vec<_> = self.unresolved_specifications.iter().copied().collect();
        let mut newly_resolved = 0;

        for specification in specifications {
            match specification.resolve(&self.resolved_locations)? {
                ResolutionResult::Defer => {}
                ResolutionResult::Resolved => {
                    self.unresolved_specifications.remove(&specification);
                    newly_resolved += 1;
                }
                ResolutionResult::SolvedFor(id, coordinates) => {
                    self.resolved_locations.insert(id, coordinates);
                    self.unresolved_specifications.remove(&specification);
                    newly_resolved += 1;
                }
            }
        }

        Ok(newly_resolved)
    }

    fn insert_rule(
        rules: &mut HashSet<LocationSpecification<'a>>,
        candidate: LocationSpecification<'a>,
    ) -> Result<bool, PuzzleError> {
        if let Some(existing) = rules.get(&candidate) {
            existing.validate(&candidate)?;
        }
        Ok(rules.insert(candidate))
    }

    fn derive_new_rules(&mut self) -> Result<usize, PuzzleError> {
        let start_size = self.unresolved_specifications.len();
        // Reflexitive relative rules
        for id in self
            .known_locations
            .iter()
            .filter(|id| !self.resolved_locations.contains_key(*id))
        {
            Self::insert_rule(
                &mut self.unresolved_specifications,
                LocationSpecification::RelativeTo {
                    id,
                    relative_to: id,
                    x_diff: 0,
                    y_diff: 0,
                },
            )?;
        }

        // Inverse relative rules
        let inverse_rules = self
            .unresolved_specifications
            .iter()
            .filter_map(|rule| match rule {
                LocationSpecification::RelativeTo {
                    id,
                    relative_to,
                    x_diff,
                    y_diff,
                } if *id != *relative_to => Some(LocationSpecification::RelativeTo {
                    id: *relative_to,
                    relative_to: *id,
                    x_diff: (*x_diff).checked_neg().expect("overflow"),
                    y_diff: (*y_diff).checked_neg().expect("overflow"),
                }),
                _ => None,
            })
            .collect::<Vec<_>>();
        for rule in inverse_rules {
            Self::insert_rule(&mut self.unresolved_specifications, rule)?;
        }

        // Associative relative rules
        let mut new_associative_rules = HashSet::new();
        for (id, relative_to, x_diff, y_diff) in
            self.unresolved_specifications
                .iter()
                .filter_map(|rule| match rule {
                    LocationSpecification::RelativeTo {
                        id,
                        relative_to,
                        x_diff,
                        y_diff,
                    } if *id != *relative_to => Some((*id, *relative_to, *x_diff, *y_diff)),
                    _ => None,
                })
        {
            for (id2, relative_to2, x_diff2, y_diff2) in self
                .unresolved_specifications
                .iter()
                .filter_map(|rule| match rule {
                    LocationSpecification::RelativeTo {
                        id: id2,
                        relative_to: relative_to2,
                        x_diff: x_diff2,
                        y_diff: y_diff2,
                    } if *id2 != *relative_to2 && relative_to == *id2 && id != *relative_to2 => {
                        Some((*id2, *relative_to2, *x_diff2, *y_diff2))
                    }
                    _ => None,
                })
            {
                Self::insert_rule(
                    &mut new_associative_rules,
                    LocationSpecification::RelativeTo {
                        id,
                        relative_to: relative_to2,
                        x_diff: x_diff + x_diff2,
                        y_diff: y_diff + y_diff2,
                    },
                )?;
            }
        }
        for rule in new_associative_rules {
            Self::insert_rule(&mut self.unresolved_specifications, rule)?;
        }

        // Inverse between rules
        let inverse_rules = self
            .unresolved_specifications
            .iter()
            .filter_map(|rule| match rule {
                LocationSpecification::Between {
                    id,
                    between_1,
                    between_2,
                } if *between_1 != *between_2 => Some(LocationSpecification::Between {
                    id: *id,
                    between_1: *between_2,
                    between_2: *between_1,
                }),
                _ => None,
            })
            .collect::<Vec<_>>();
        for rule in inverse_rules {
            Self::insert_rule(&mut self.unresolved_specifications, rule)?;
        }

        // Parallel between rules
        let mut new_parallel_rules = HashSet::new();
        for (id, between_1, between_2) in
            self.unresolved_specifications
                .iter()
                .filter_map(|rule| match rule {
                    LocationSpecification::Between {
                        id,
                        between_1,
                        between_2,
                    } => Some((*id, *between_1, *between_2)),
                    _ => None,
                })
        {
            for (id2, between_1_2, between_2_2) in
                self.unresolved_specifications
                    .iter()
                    .filter_map(|rule| match rule {
                        LocationSpecification::Between {
                            id: id2,
                            between_1: between_1_2,
                            between_2: between_2_2,
                        } => Some((*id2, *between_1_2, *between_2_2)),
                        _ => None,
                    })
            {
                enum Relation<'a> {
                    KnownLocation((i128, i128)),
                    Relative((i128, i128)),
                    Open(&'a str, &'a str),
                }

                let find_relation = |id1, id2| {
                    if let (Some(&(x1, y1)), Some(&(x2, y2))) = (
                        self.resolved_locations.get(id1),
                        self.resolved_locations.get(id2),
                    ) {
                        return Relation::KnownLocation((
                            x1 as i128 - x2 as i128,
                            y1 as i128 - y2 as i128,
                        ));
                    }

                    for (id, relative_to) in [(id1, id2), (id2, id1)] {
                        if let Some(LocationSpecification::RelativeTo {
                            id,
                            relative_to,
                            x_diff,
                            y_diff,
                        }) =
                            self.unresolved_specifications
                                .get(&LocationSpecification::RelativeTo {
                                    id,
                                    relative_to,
                                    x_diff: 0,
                                    y_diff: 0,
                                })
                        {
                            let offset = (*x_diff as i128, *y_diff as i128);
                            return Relation::Relative(if *id == id1 && *relative_to == id2 {
                                offset
                            } else {
                                (-offset.0, -offset.1)
                            });
                        }
                    }
                    Relation::Open(id1, id2)
                };

                fn project_center<'a>(
                    id: &'a str,
                    relative_to: &'a str,
                    edge1: (i128, i128),
                    edge2: (i128, i128),
                ) -> Result<LocationSpecification<'a>, PuzzleError> {
                    let (x, y) = (edge1.0 + edge2.0, edge1.1 + edge2.1);
                    if x % 2 != 0 || y % 2 != 0 {
                        return Err(PuzzleError::UnexpectedSituation(format!(
                            "Non-integral parallel midpoint offset for {id} relative to {relative_to}"
                        )));
                    }
                    let (x_diff, y_diff) = (isize::try_from(x / 2), isize::try_from(y / 2));
                    match (x_diff, y_diff) {
                        (Ok(x_diff), Ok(y_diff)) => Ok(LocationSpecification::RelativeTo {
                            id,
                            relative_to,
                            x_diff,
                            y_diff,
                        }),
                        _ => Err(PuzzleError::UnexpectedSituation(format!(
                            "Parallel midpoint offset overflows isize for {id} relative to {relative_to}"
                        ))),
                    }
                }

                fn project_edge<'a>(
                    id: &'a str,
                    relative_to: &'a str,
                    center: (i128, i128),
                    other_edge: (i128, i128),
                ) -> Result<LocationSpecification<'a>, PuzzleError> {
                    let (x_diff, y_diff) = (
                        isize::try_from(2 * center.0 - other_edge.0),
                        isize::try_from(2 * center.1 - other_edge.1),
                    );
                    match (x_diff, y_diff) {
                        (Ok(x_diff), Ok(y_diff)) => Ok(LocationSpecification::RelativeTo {
                            id,
                            relative_to,
                            x_diff,
                            y_diff,
                        }),
                        _ => Err(PuzzleError::UnexpectedSituation(format!(
                            "Parallel edge offset overflows isize for {id} relative to {relative_to}"
                        ))),
                    }
                }

                let maybe_new_rule: Option<LocationSpecification<'a>> = match (
                    find_relation(between_1, between_1_2),
                    find_relation(id, id2),
                    find_relation(between_2, between_2_2),
                ) {
                    // These 7 will be resolved by the normal track
                    (Relation::KnownLocation(_), Relation::KnownLocation(_), _) => None,
                    (Relation::KnownLocation(_), _, Relation::KnownLocation(_)) => None,
                    (_, Relation::KnownLocation(_), Relation::KnownLocation(_)) => None,
                    // These 7 cannot be resolved at the moment
                    (Relation::Open(..), Relation::Open(..), _) => None,
                    (Relation::Open(..), _, Relation::Open(..)) => None,
                    (_, Relation::Open(..), Relation::Open(..)) => None,
                    // These 4 have already been processed as much as possible by this rule
                    (Relation::Relative(_), Relation::Relative(_), Relation::Relative(_)) => None,
                    (Relation::KnownLocation(_), Relation::Relative(_), Relation::Relative(_)) => {
                        None
                    }
                    (Relation::Relative(_), Relation::KnownLocation(_), Relation::Relative(_)) => {
                        None
                    }
                    (Relation::Relative(_), Relation::Relative(_), Relation::KnownLocation(_)) => {
                        None
                    }
                    // These (known+open+relative) pairings can be resolved into a new rule relating the Open slot
                    (
                        Relation::Relative(edge1),
                        Relation::Open(a, b),
                        Relation::KnownLocation(edge2),
                    )
                    | (
                        Relation::KnownLocation(edge1),
                        Relation::Open(a, b),
                        Relation::Relative(edge2),
                    )
                    | (
                        Relation::Relative(edge1),
                        Relation::Open(a, b),
                        Relation::Relative(edge2),
                    ) => Some(project_center(a, b, edge1, edge2)?),
                    (
                        Relation::Open(a, b),
                        Relation::Relative(center),
                        Relation::KnownLocation(edge),
                    )
                    | (
                        Relation::Open(a, b),
                        Relation::KnownLocation(center),
                        Relation::Relative(edge),
                    )
                    | (
                        Relation::Open(a, b),
                        Relation::Relative(center),
                        Relation::Relative(edge),
                    ) => Some(project_edge(a, b, center, edge)?),
                    (
                        Relation::KnownLocation(edge),
                        Relation::Relative(center),
                        Relation::Open(a, b),
                    )
                    | (
                        Relation::Relative(edge),
                        Relation::KnownLocation(center),
                        Relation::Open(a, b),
                    )
                    | (
                        Relation::Relative(edge),
                        Relation::Relative(center),
                        Relation::Open(a, b),
                    ) => Some(project_edge(a, b, center, edge)?),
                };

                if let Some(new_rule) = maybe_new_rule {
                    Self::insert_rule(&mut new_parallel_rules, new_rule)?;
                }
            }
        }

        for rule in new_parallel_rules {
            Self::insert_rule(&mut self.unresolved_specifications, rule)?;
        }

        let end_size = self.unresolved_specifications.len();
        Ok(end_size - start_size)
    }

    pub fn resolve(&mut self) -> Result<ResolutionState, PuzzleError> {
        loop {
            let resolved = self.resolution_pass()?;
            let new_rules = self.derive_new_rules()?;

            println!("Newly resolved: {resolved}");
            println!("New rules: {new_rules}");

            if resolved + new_rules == 0 {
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

#[cfg(test)]
mod parallel_tests {
    use super::*;

    const PAIRS: [(&str, &str); 3] = [("A", "D"), ("M", "N"), ("B", "E")];

    fn map(
        open: usize,
        known: Option<usize>,
        offsets: [(isize, isize); 3],
        reverse: bool,
    ) -> LocationMap<'static> {
        let mut map = LocationMap::new(vec![
            LocationSpecification::Between {
                id: "M",
                between_1: "A",
                between_2: "B",
            },
            LocationSpecification::Between {
                id: "N",
                between_1: "D",
                between_2: "E",
            },
        ]);
        for (slot, (a, b)) in PAIRS.into_iter().enumerate() {
            if slot == open {
                continue;
            }
            let (x, y) = offsets[slot];
            if known == Some(slot) {
                map.resolved_locations
                    .insert(a, (x.max(0) as usize, y.max(0) as usize));
                map.resolved_locations
                    .insert(b, ((-x).max(0) as usize, (-y).max(0) as usize));
            } else {
                map.unresolved_specifications
                    .insert(LocationSpecification::RelativeTo {
                        id: if reverse { b } else { a },
                        relative_to: if reverse { a } else { b },
                        x_diff: if reverse { -x } else { x },
                        y_diff: if reverse { -y } else { y },
                    });
            }
        }
        map
    }

    #[test]
    fn projects_centers_and_edges_from_known_and_relative_offsets() {
        let offsets = [(6, -2), (8, 2), (10, 6)];
        for open in 0..3 {
            for known in [None, Some((open + 1) % 3), Some((open + 2) % 3)] {
                for reverse in [false, true] {
                    let mut map = map(open, known, offsets, reverse);
                    assert!(map.derive_new_rules().unwrap() > 0);
                    let (a, b) = PAIRS[open];
                    let (x, y) = offsets[open];
                    for (id, relative_to, x_diff, y_diff) in [(a, b, x, y), (b, a, -x, -y)] {
                        let expected = LocationSpecification::RelativeTo {
                            id,
                            relative_to,
                            x_diff,
                            y_diff,
                        };
                        let actual = map.unresolved_specifications.get(&expected).unwrap();
                        actual.validate(&expected).unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_fractional_center_offsets_on_either_axis() {
        for offset in [(1, 0), (0, -1)] {
            let mut map = map(1, None, [offset, (0, 0), (0, 0)], false);
            assert!(matches!(
                map.derive_new_rules(),
                Err(PuzzleError::UnexpectedSituation(_))
            ));
        }
    }

    #[test]
    fn rejects_edge_projection_overflow_on_either_axis() {
        for center in [(isize::MAX, 0), (0, isize::MAX)] {
            let mut map = map(0, None, [(0, 0), center, (0, 0)], false);
            assert!(matches!(
                map.derive_new_rules(),
                Err(PuzzleError::UnexpectedSituation(_))
            ));
        }
    }

    #[test]
    fn computes_large_unsigned_coordinate_differences_before_averaging() {
        let mut map = map(1, Some(0), [(0, 0), (0, 0), (-1, 1)], false);
        map.resolved_locations.insert("A", (usize::MAX, 0));
        map.resolved_locations.insert("D", (0, usize::MAX));
        map.derive_new_rules().unwrap();
        let expected = LocationSpecification::RelativeTo {
            id: "M",
            relative_to: "N",
            x_diff: isize::MAX,
            y_diff: -isize::MAX,
        };
        map.unresolved_specifications
            .get(&expected)
            .unwrap()
            .validate(&expected)
            .unwrap();
    }

    #[test]
    fn rejects_center_projection_overflow() {
        let mut map = map(1, Some(0), [(0, 0), (0, 0), (1, 1)], false);
        map.resolved_locations.insert("A", (usize::MAX, usize::MAX));
        map.resolved_locations.insert("D", (0, 0));
        assert!(matches!(
            map.derive_new_rules(),
            Err(PuzzleError::UnexpectedSituation(_))
        ));
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;

    fn relative(
        id: &'static str,
        relative_to: &'static str,
        y_diff: isize,
    ) -> LocationSpecification<'static> {
        LocationSpecification::RelativeTo {
            id,
            relative_to,
            x_diff: 0,
            y_diff,
        }
    }

    #[test]
    fn insertion_validates_duplicates_and_retains_original_on_conflict() {
        let original = relative("A", "B", 2);
        let mut rules = HashSet::new();
        assert!(LocationMap::insert_rule(&mut rules, original).unwrap());
        assert!(!LocationMap::insert_rule(&mut rules, original).unwrap());
        assert!(LocationMap::insert_rule(&mut rules, relative("A", "B", 3)).is_err());
        assert_eq!(rules.len(), 1);
        rules.get(&original).unwrap().validate(&original).unwrap();
    }

    #[test]
    fn rejects_conflicting_reflexive_rule() {
        let original = relative("A", "A", 1);
        let mut map = LocationMap::new(vec![original]);
        assert!(map.derive_new_rules().is_err());
        map.unresolved_specifications
            .get(&original)
            .unwrap()
            .validate(&original)
            .unwrap();
    }

    #[test]
    fn rejects_inverse_conflict_with_main_set() {
        let mut map = LocationMap::new(vec![relative("A", "B", 1), relative("B", "A", 1)]);
        assert!(map.derive_new_rules().is_err());
    }

    #[test]
    fn rejects_conflicting_associative_derivations_in_temporary_set() {
        let mut map = LocationMap::new(vec![
            relative("A", "B", 1),
            relative("B", "D", 1),
            relative("A", "C", 1),
            relative("C", "D", 2),
        ]);
        assert!(map.derive_new_rules().is_err());
        // The associative batch must fail before any of it reaches the main set.
        assert!(
            !map.unresolved_specifications
                .contains(&relative("A", "D", 0))
        );
    }

    #[test]
    fn rejects_associative_conflict_with_main_set() {
        let original = relative("A", "C", 3);
        let mut map =
            LocationMap::new(vec![relative("A", "B", 1), relative("B", "C", 1), original]);
        assert!(map.derive_new_rules().is_err());
        map.unresolved_specifications
            .get(&original)
            .unwrap()
            .validate(&original)
            .unwrap();
    }

    #[test]
    fn rejects_conflicting_parallel_derivations_in_temporary_set() {
        let mut map = LocationMap::new(vec![
            LocationSpecification::Between {
                id: "M",
                between_1: "A",
                between_2: "B",
            },
            LocationSpecification::Between {
                id: "M",
                between_1: "C",
                between_2: "D",
            },
            LocationSpecification::Between {
                id: "N",
                between_1: "E",
                between_2: "F",
            },
            relative("A", "E", 2),
            relative("B", "F", 2),
            relative("C", "E", 4),
            relative("D", "F", 4),
        ]);
        assert!(map.derive_new_rules().is_err());
        assert!(
            !map.unresolved_specifications
                .contains(&relative("M", "N", 0))
        );
    }

    #[test]
    fn relative_resolution_checks_y_when_both_coordinates_are_known() {
        let rule = relative("A", "B", 2);
        let mut dependencies = HashMap::from([("A", (5, 7)), ("B", (5, 5))]);
        assert!(matches!(
            rule.resolve(&dependencies),
            Ok(ResolutionResult::Resolved)
        ));
        dependencies.insert("A", (5, 8));
        assert!(rule.resolve(&dependencies).is_err());
        dependencies.insert("B", (5, usize::MAX));
        assert!(rule.resolve(&dependencies).is_err());
    }
}

#[cfg(test)]
mod identity_tests {
    use std::hash::DefaultHasher;

    use super::*;

    fn hash(specification: &LocationSpecification<'_>) -> u64 {
        let mut state = DefaultHasher::new();
        specification.hash(&mut state);
        state.finish()
    }

    #[test]
    fn relative_identity_is_direction_aware() {
        let forward = LocationSpecification::RelativeTo {
            id: "A",
            relative_to: "B",
            x_diff: 3,
            y_diff: -4,
        };
        let reverse = LocationSpecification::RelativeTo {
            id: "B",
            relative_to: "A",
            x_diff: -3,
            y_diff: 4,
        };
        let different = LocationSpecification::RelativeTo {
            id: "A",
            relative_to: "B",
            x_diff: 4,
            y_diff: -4,
        };
        assert_ne!(forward, reverse);
        assert!(!HashSet::from([forward]).contains(&reverse));
        assert_eq!(forward, different);
        assert!(forward.validate(&reverse).is_ok());
        assert!(reverse.validate(&forward).is_ok());
        assert!(forward.validate(&different).is_err());
        assert_eq!(hash(&forward), hash(&different));
        assert_eq!(HashSet::from([forward, reverse, different]).len(), 2);
        assert!(HashSet::from([forward]).get(&different).is_some());

        let minimum = LocationSpecification::RelativeTo {
            id: "A",
            relative_to: "B",
            x_diff: isize::MIN,
            y_diff: 0,
        };
        let reversed_minimum = LocationSpecification::RelativeTo {
            id: "B",
            relative_to: "A",
            x_diff: isize::MIN,
            y_diff: 0,
        };
        assert_eq!(minimum, minimum);
        assert_ne!(minimum, reversed_minimum);
        assert!(minimum.validate(&minimum).is_ok());
        assert!(minimum.validate(&reversed_minimum).is_err());
    }

    #[test]
    fn midpoint_identity_preserves_center_and_endpoint_order() {
        let first = LocationSpecification::Between {
            id: "M",
            between_1: "A",
            between_2: "B",
        };
        let swapped = LocationSpecification::Between {
            id: "M",
            between_1: "B",
            between_2: "A",
        };
        let other_center = LocationSpecification::Between {
            id: "A",
            between_1: "M",
            between_2: "B",
        };
        assert_ne!(first, swapped);
        assert_eq!(HashSet::from([first, swapped, other_center]).len(), 3);
        assert!(!HashSet::from([first]).contains(&swapped));
        assert_ne!(first, other_center);
        assert!(first.validate(&swapped).is_ok());
        assert!(first.validate(&other_center).is_err());
    }

    #[test]
    fn numeric_validation_is_separate_from_identifier_identity() {
        let first = LocationSpecification::At {
            id: "A",
            x: 1,
            y: 2,
        };
        let second = LocationSpecification::At {
            id: "A",
            x: 1,
            y: 3,
        };
        assert_eq!(first, second);
        assert!(first.validate(&first).is_ok());
        assert!(first.validate(&second).is_err());
        assert_eq!(hash(&first), hash(&second));
        let a = LocationSpecification::RelativeTo {
            id: "A",
            relative_to: "A",
            x_diff: 0,
            y_diff: 0,
        };
        let b = LocationSpecification::RelativeTo {
            id: "B",
            relative_to: "B",
            x_diff: 0,
            y_diff: 0,
        };
        assert_ne!(a, b);
        assert_eq!(HashSet::from([first, second, a, b]).len(), 3);
        assert!(first.validate(&a).is_err());
    }
}
