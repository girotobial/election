use std::collections::BTreeMap;

use crate::{Ballot, quota::QuotaFn};

/// Results of a vote count
#[derive(Debug, Clone)]
pub struct Count(BTreeMap<String, u32>);

impl Count {
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub fn get_count_mut(&mut self, candidate: &str) -> &mut u32 {
        if !self.0.contains_key(candidate) {
            let _ = self.0.insert(candidate.to_owned(), 0);
        }
        self.0
            .get_mut(candidate)
            .expect("Not possible for key to be missing")
    }

    pub fn insert(&mut self, candidate: &str) {
        let _ = self.0.insert(candidate.to_owned(), 0);
    }

    pub fn results(&self) -> Vec<(String, u32)> {
        self.0
            .iter()
            .map(|(key, value)| (key.clone(), *value))
            .collect()
    }

    pub fn count_winners(&self, quota: u32) -> u32 {
        self.0.iter().fold(0, |acc, count| {
            if *count.1 >= quota {
                return acc + 1;
            }
            acc
        })
    }
}

/// Count the votes in an election using STV
///
/// # Example
///
/// ```
/// use stv_core::{count, Vote, Ballot};
///  
/// ```
pub fn count(
    ballots: &mut [Ballot],
    total_seats: u32,
    quota_fn: QuotaFn,
) -> Result<Vec<Count>, String> {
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
        let last_place = match count.0.pop_last() {
            Some(candidate) => candidate,
            None => return Err("Out of candidates".to_owned()),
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
