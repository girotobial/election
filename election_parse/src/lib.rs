//! Crate for parsing ballots and votes from raw data
use std::collections::BTreeSet;

use election_core::{Ballot, Vote};

pub mod sheets;

/// Parses a ballot from a line of text.
///
/// # Examples
///
/// ```
/// use election_parse::parse_ballot;
///
/// let ballot_text = "Alice,Bob,Charlie,Dave,Egan";
/// let mut ballot = parse_ballot(ballot_text);
///
/// for (preference, candidate) in ["Alice", "Bob", "Charlie", "Dave", "Egan"].iter().enumerate() {
///     let vote = ballot.votes.pop_first().expect("As many votes as there are candidates");
///     assert_eq!(vote.candidate(), *candidate);
///     assert_eq!(vote.preference(), (preference + 1).try_into().unwrap());
/// }
/// ```
#[must_use]
pub fn parse_ballot(ballot_string: &str) -> Ballot {
    let votes: BTreeSet<_> = ballot_string
        .trim()
        .split(',')
        .enumerate()
        .map(|(i, c)| Vote::new(c, u32::try_from(i + 1).unwrap_or_default()))
        .collect();
    Ballot::new(votes)
}

/// Parses a series of ballots from a text entry
pub fn parse_ballots(ballot_text: &str) -> Vec<Ballot> {
    ballot_text.trim().lines().map(parse_ballot).collect()
}

#[cfg(test)]
mod test {
    use super::parse_ballots;

    const TEST_BALLOTS: &str = "
        Alice,Bob,Charlie,Dave,Egan
        Alice,Bob,Charlie,Egan,Dave
        Alice,Charlie,Bob,Dave,Egan
        Alice,Charlie,Bob,Egan,Dave
        Alice,Dave,Bob,Charlie,Egan
        Alice,Bob,Dave,Charlie,Egan
        Alice,Charlie,Dave,Bob,Egan
        Alice,Bob,Charlie,Dave,Egan
        Alice,Bob,Charlie,Egan,Dave
        Alice,Charlie,Bob,Dave,Egan
        Bob,Alice,Charlie,Dave,Egan
        Bob,Alice,Dave,Charlie,Egan
        Bob,Charlie,Alice,Dave,Egan
        Bob,Charlie,Dave,Alice,Egan
        Bob,Dave,Alice,Charlie,Egan
        Bob,Alice,Charlie,Egan,Dave
        Bob,Charlie,Alice,Egan,Dave
        Bob,Alice,Dave,Charlie,Egan
        Bob,Charlie,Dave,Alice,Egan
        Bob,Alice,Charlie,Dave,Egan
        Charlie,Alice,Bob,Dave,Egan
        Charlie,Bob,Alice,Dave,Egan
        Charlie,Alice,Dave,Bob,Egan
        Charlie,Bob,Dave,Alice,Egan
        Charlie,Dave,Alice,Bob,Egan
        Charlie,Alice,Bob,Egan,Dave
        Charlie,Bob,Alice,Egan,Dave
        Charlie,Dave,Bob,Alice,Egan
        Charlie,Alice,Dave,Bob,Egan
        Charlie,Bob,Alice,Dave,Egan
        Dave,Alice,Bob,Charlie,Egan
        Dave,Bob,Alice,Charlie,Egan
        Dave,Charlie,Alice,Bob,Egan
        Dave,Alice,Charlie,Bob,Egan
        Dave,Bob,Charlie,Alice,Egan
        Dave,Charlie,Bob,Alice,Egan
        Dave,Alice,Bob,Egan,Charlie
        Dave,Bob,Alice,Egan,Charlie
        Egan,Alice,Bob,Charlie,Dave
        Egan,Bob,Alice,Charlie,Dave
        Egan,Charlie,Alice,Bob,Dave
        Egan,Dave,Alice,Bob,Charlie
        Egan,Alice,Charlie,Bob,Dave
        Egan,Bob,Charlie,Alice,Dave
        Egan,Charlie,Bob,Alice,Dave
        Alice,Bob
        Bob,Charlie,Alice
        Charlie,Alice
        Dave
        Egan,Alice,Bob
    ";
    #[test]
    fn test_parse_ballots() {
        let ballots = parse_ballots(TEST_BALLOTS);
        {
            let first_ballots = &ballots[0];
            assert_eq!(first_ballots.votes.first().unwrap().candidate(), "Alice");
            assert_eq!(first_ballots.votes.first().unwrap().preference(), 1);
        }
        assert_eq!(ballots[ballots.len() - 2].votes.len(), 1);
    }
}
