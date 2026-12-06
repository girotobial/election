//! Parse a google sheets csv
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    error::Error,
    fmt, io,
    path::Path,
};

use election_core::{Ballot, Vote}; // Use crate::{Ballot, Vote} inside stv_core.

/// All the elections for the awards
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Election {
    /// Best Beginner Award
    BestBeginner,
    /// Player most improved this year
    MostImproved,
    /// The best duo as voted by members
    BestTeam,
    /// The player with the most integrity / fairest
    IntegrityAward,
    /// The player you most want to player with
    BestTeamPlayerAward,
}

impl Election {
    /// All election types in an array
    pub const ALL: [Self; 5] = [
        Self::BestBeginner,
        Self::MostImproved,
        Self::BestTeam,
        Self::IntegrityAward,
        Self::BestTeamPlayerAward,
    ];

    fn from_heading(heading: &str) -> Option<Self> {
        // Google Forms includes the question's parenthetical description
        // before the candidate name.
        let title = heading.split_once(" (").map_or(heading, |(title, _)| title);

        match title.trim() {
            "Best Beginner" => Some(Self::BestBeginner),
            "Most Improved" => Some(Self::MostImproved),
            "The Best Team" | "Best Team" => Some(Self::BestTeam),
            "The Integrity Award" => Some(Self::IntegrityAward),
            "The Best Team Player Award" => Some(Self::BestTeamPlayerAward),
            _ => None,
        }
    }
}

impl fmt::Display for Election {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BestBeginner => "Best Beginner",
            Self::MostImproved => "Most Improved",
            Self::BestTeam => "Best Team",
            Self::IntegrityAward => "The Integrity Award",
            Self::BestTeamPlayerAward => "The Best Team Player Award",
        })
    }
}

/// Load the ballots from the csv
pub fn load_ballots(
    path: impl AsRef<Path>,
) -> Result<BTreeMap<Election, Vec<Ballot>>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(path)?;
    let mut columns = BTreeMap::<Election, Vec<(usize, String)>>::new();

    for (index, header) in reader.headers()?.iter().enumerate() {
        let Some((heading, candidate)) = header.trim().rsplit_once(" [") else {
            continue;
        };
        let Some(election) = Election::from_heading(heading) else {
            continue;
        };
        let candidate = candidate
            .strip_suffix(']')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| invalid_data(format!("Invalid candidate header {header:?}")))?;

        columns
            .entry(election)
            .or_default()
            .push((index, candidate.to_owned()));
    }

    let mut ballots = BTreeMap::new();
    for election in Election::ALL {
        if !columns.contains_key(&election) {
            return Err(invalid_data(format!("No columns found for {election:?}")).into());
        }
        #[allow(unused_results)]
        ballots.insert(election, Vec::new());
    }

    for (index, record) in reader.records().enumerate() {
        let record = record?;
        let row = index + 2; // The header is CSV record 1.

        for (&election, candidates) in &columns {
            if let Some(ballot) = parse_ballot(&record, row, election, candidates)? {
                ballots.entry(election).or_default().push(ballot);
            }
        }
    }

    Ok(ballots)
}

fn parse_ballot(
    record: &csv::StringRecord,
    row: usize,
    election: Election,
    candidates: &[(usize, String)],
) -> io::Result<Option<Ballot>> {
    let mut rank_by_candidate = HashMap::<&str, u32>::new();
    let mut candidate_by_rank = BTreeMap::<u32, &str>::new();

    for (column, candidate) in candidates {
        let candidate = candidate.as_str();
        let value = record[*column].trim();
        if value.is_empty() {
            continue;
        }

        let rank = parse_rank(value).ok_or_else(|| {
            invalid_data(format!(
                "CSV record {row}, {election:?}: invalid rank {value:?} for {candidate}"
            ))
        })?;

        if let Some(&previous) = rank_by_candidate.get(candidate) {
            if previous != rank {
                return Err(invalid_data(format!(
                    "CSV record {row}, {election:?}: {candidate} has ranks {previous} and {rank}"
                )));
            }
            continue;
        }

        if let Some(other) = candidate_by_rank.insert(rank, candidate) {
            return Err(invalid_data(format!(
                "CSV record {row}, {election:?}: {other} and {candidate} both have rank {rank}"
            )));
        }

        #[allow(unused_results)]
        rank_by_candidate.insert(candidate, rank);
    }

    if candidate_by_rank.is_empty() {
        return Ok(None);
    }

    let votes = candidate_by_rank
        .into_iter()
        .map(|(rank, candidate)| Vote::new(candidate, rank))
        .collect::<BTreeSet<_>>();

    Ok(Some(Ballot::new(votes)))
}

fn parse_rank(value: &str) -> Option<u32> {
    let digits = value.trim_end_matches(|ch: char| ch.is_ascii_alphabetic());
    let rank = digits.parse::<u32>().ok().filter(|&rank| rank > 0)?;

    let expected_suffix = match rank % 100 {
        11..=13 => "th",
        _ => match rank % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };

    let suffix = &value[digits.len()..];
    (suffix.is_empty() || suffix.eq_ignore_ascii_case(expected_suffix)).then_some(rank)
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
