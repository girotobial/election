//! Counting methods for elections
use crate::{Ballot, quota::QuotaFn};
use num_traits::{ConstOne, ConstZero, Num};
use std::collections::BTreeMap;
use std::fmt;

/// Results of a vote count
#[derive(Debug, Clone)]
pub struct Count<T: Num + ConstZero + Copy + PartialOrd>(BTreeMap<String, T>);

impl<T: Num + ConstZero + Copy + PartialOrd> Count<T> {
    /// Creates a new count
    ///
    /// # Example
    ///
    /// ```
    /// use election_core::counting::Count;
    /// let count: Count<u32> = Count::new();
    /// ```
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Gets a mutable reference to a candidates vote count,
    /// creates the candidate if they haven't been registered yet.
    ///
    /// # Example
    ///
    /// ```
    /// use election_core::counting::Count;
    /// let mut count: Count<u32> = Count::new();
    /// let votes = count.get_count_mut("Alice");
    /// assert_eq!(*votes, 0);
    /// ```
    pub fn get_count_mut(&mut self, candidate: &str) -> &mut T {
        if !self.0.contains_key(candidate) {
            let _ = self.0.insert(candidate.to_owned(), T::ZERO);
        }
        self.0
            .get_mut(candidate)
            .expect("Not possible for key to be missing")
    }

    /// Gets the results of a count
    pub fn results(&self) -> Vec<(String, T)> {
        self.0
            .iter()
            .map(|(key, value)| (key.clone(), *value))
            .collect()
    }
    /// The number of counts
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Is the count empty
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<T: Num + ConstZero + ConstOne + Copy + PartialOrd + PartialOrd<u32>> Count<T> {
    /// Counts the winners of a count using the provided quota system
    pub fn count_winners(&self, quota: u32) -> T {
        self.0.iter().fold(T::ZERO, |acc, count| {
            if *count.1 >= quota {
                return acc + T::ONE;
            }
            acc
        })
    }
}

impl<T: Num + ConstZero + Copy + PartialOrd> Default for Count<T> {
    fn default() -> Self {
        Count::new()
    }
}

impl<T> fmt::Display for Count<T>
where
    T: Num + ConstZero + Copy + PartialOrd + fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(width) = self.0.keys().map(|name| name.chars().count()).max() else {
            return writeln!(f, "  (no candidates)");
        };

        for (candidate, score) in &self.0 {
            write!(f, "  {candidate:<width$}  ")?;

            match f.precision() {
                Some(precision) => writeln!(f, "{score:.precision$}")?,
                None => writeln!(f, "{score}")?,
            }
        }

        Ok(())
    }
}

/// Count the ballot
#[derive(Debug)]
pub struct PreferenceCount {
    counts: BTreeMap<String, Vec<u32>>,
    max_rank: usize,
}

impl PreferenceCount {
    /// Create a preference count from ballots
    pub fn from_ballots(ballots: &[Ballot]) -> Self {
        let votes = || ballots.iter().flat_map(|ballot| ballot.votes.iter());

        let max_rank = votes()
            .map(|vote| vote.preference() as usize)
            .max()
            .unwrap_or(0);

        let mut counts = BTreeMap::new();

        for vote in votes() {
            let rank = vote.preference() as usize;
            assert!(rank > 0, "ballot preferences start at 1");

            let candidate_counts = counts
                .entry(vote.candidate().to_owned())
                .or_insert_with(|| vec![0; max_rank]);

            candidate_counts[rank - 1] += 1;
        }

        Self { counts, max_rank }
    }

    /// The maximum rank of the prefence
    pub fn max_rank(&self) -> usize {
        self.max_rank
    }

    /// Get the counts for a specific candidate
    pub fn counts_for(&self, candidate: &str) -> Option<&[u32]> {
        self.counts.get(candidate).map(Vec::as_slice)
    }
}

impl From<&[Ballot]> for PreferenceCount {
    fn from(value: &[Ballot]) -> Self {
        Self::from_ballots(value)
    }
}

impl fmt::Display for PreferenceCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.counts.is_empty() {
            return f.write_str("(no candidates)");
        }

        let heading = "Candidate";
        let name_width = self
            .counts
            .keys()
            .map(|name| name.chars().count())
            .max()
            .unwrap_or(0)
            .max(heading.len());

        let score_width = self
            .counts
            .values()
            .flatten()
            .map(|score| score.to_string().len())
            .max()
            .unwrap_or(1)
            .max(self.max_rank.to_string().len());

        write!(f, "{heading:<name_width$}")?;
        for rank in 1..=self.max_rank {
            write!(f, "  {rank:>score_width$}")?;
        }

        for (candidate, scores) in &self.counts {
            write!(f, "\n{candidate:<name_width$}")?;
            for score in scores {
                write!(f, "  {score:>score_width$}")?;
            }
        }

        Ok(())
    }
}

/// Count the votes in an election using STV
pub fn stv_count(
    ballots: &mut [Ballot],
    total_seats: u32,
    quota_fn: QuotaFn,
) -> Result<Vec<Count<u32>>, String> {
    let quota = quota_fn(ballots.len() as u32, total_seats);

    let mut counts = Vec::new();

    // Count first choices
    let mut count = Count::new();
    for ballot in ballots.iter_mut() {
        let first_vote = match ballot.votes.first() {
            Some(vote) => vote,
            None => continue,
        };
        let candidate = first_vote.candidate();
        let candidate_count = count.get_count_mut(candidate);
        *candidate_count += 1;
        ballot.allocated_to = Some(candidate.to_owned());
    }
    let seats_won = count.count_winners(quota);
    counts.push(count.clone());
    if seats_won >= total_seats {
        return Ok(counts);
    }

    let mut winners_found = false;

    while !winners_found {
        //Eliminate last place candidate
        if count.len() == 1 {
            break;
        }
        let last_place = match count.0.pop_last() {
            Some(candidate) => candidate,
            None => break,
        };
        for ballot in ballots
            .iter_mut()
            .filter(|b| b.allocated_to == Some(last_place.0.clone()))
        {
            let _ = ballot.votes.pop_first();
            if let Some(new_vote) = ballot.votes.first() {
                ballot.allocated_to = Some(new_vote.candidate().to_owned());
                let candidate_count = count.get_count_mut(new_vote.candidate());
                *candidate_count += 1;
            } else {
                continue;
            }
        }
        counts.push(count.clone());
        let seats_won = count.count_winners(quota);
        if seats_won >= total_seats {
            winners_found = true;
        }
    }

    Ok(counts)
}

/// Counts the ballots using the Boda couting method
pub fn boda_count(ballots: &[Ballot]) -> Count<u32> {
    let mut count = Count::new();

    for ballot in ballots {
        let mut points = 5;
        for vote in ballot.votes.iter() {
            if points < 1 {
                break;
            }
            let candidate = vote.candidate();
            let candidate_votes = count.get_count_mut(candidate);
            *candidate_votes += points;
            points -= 1;
        }
    }
    count
}

/// Counts the ballots using the Dowdell counting method
pub fn dowdall_count(ballots: &[Ballot]) -> Count<f32> {
    let mut count = Count::new();

    for ballot in ballots {
        for (index, vote) in ballot.votes.iter().enumerate() {
            let points = 1f32 / (index as f32 + 1f32);
            let candidate = vote.candidate();
            let candidate_votes = count.get_count_mut(candidate);
            *candidate_votes += points;
        }
    }
    count
}

/// Counts the ballots using the approval voting method
pub fn approval_count(ballots: &[Ballot]) -> Count<u32> {
    let mut count = Count::new();
    for ballot in ballots {
        for vote in ballot.votes.iter() {
            let candidate_votes = count.get_count_mut(vote.candidate());
            *candidate_votes += 1;
        }
    }
    count
}

#[cfg(test)]
mod test {
    use crate::{ballot, counting::stv_count, quota::exact_droop};

    #[test]
    fn test_tie_break() {
        let mut test_ballots = [
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Alice", "Bob"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Bob", "Alice"),
            ballot!("Charlie", "Bob", "Alice"),
            ballot!("Charlie", "Bob", "Alice"),
            ballot!("Charlie", "Bob", "Alice"),
            ballot!("Dave", "Alice", "Bob"),
            ballot!("Dave", "Alice", "Bob"),
            ballot!("Dave", "Alice", "Bob"),
            ballot!("Dave", "Alice", "Bob"),
            ballot!("Dave", "Bob", "Alice"),
            ballot!("Dave", "Bob", "Alice"),
            ballot!("Dave", "Bob", "Alice"),
            ballot!("Eve", "Alice", "Bob"),
            ballot!("Eve", "Alice", "Bob"),
            ballot!("Eve", "Bob", "Alice"),
            ballot!("Eve", "Bob", "Alice"),
            ballot!("Eve", "Bob", "Alice"),
            ballot!("Frank", "Eve", "Bob", "Alice"),
            ballot!("Frank", "Eve", "Bob", "Alice"),
            ballot!("Frank", "Eve", "Bob", "Alice"),
            ballot!("Frank", "Dave", "Alice", "Bob"),
        ];
        let counts = stv_count(&mut test_ballots, 1, exact_droop).unwrap();
        let winner = counts.last().unwrap().results();
        assert_eq!(winner[0].0, "Bob");
    }
}
