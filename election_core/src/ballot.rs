use std::collections::BTreeSet;

/// A complete ballot placed by a voter
#[derive(Debug, Clone)]
pub struct Ballot {
    /// All votes cast in order
    pub votes: BTreeSet<Vote>,
    /// The candidate the vote has been assigned to
    pub allocated_to: Option<String>,
}

impl Ballot {
    /// Create a new Ballot
    pub fn new(votes: impl Into<BTreeSet<Vote>>) -> Self {
        Self {
            votes: votes.into(),
            allocated_to: None,
        }
    }
}

/// A single tick box for a candidate
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub struct Vote {
    candidate: String,
    preference: u32,
}

impl Ord for Vote {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.preference.cmp(&other.preference)
    }
}

impl PartialOrd for Vote {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Vote {
    /// Creats a Vote for a given candidate
    ///
    /// # Examples
    ///
    /// ```
    /// use election_core::Vote;
    /// Vote::new("Alice", 1);
    /// ```
    pub fn new(candidate: impl Into<String>, preference: u32) -> Self {
        Self {
            candidate: candidate.into(),
            preference,
        }
    }
    /// Gets the candidate for the Vote
    ///
    /// # Examples
    ///
    /// ```
    /// use election_core::Vote;
    /// let vote = Vote::new("Alice", 1);
    /// assert_eq!(vote.candidate(), "Alice");
    /// ```
    pub fn candidate(&self) -> &str {
        self.candidate.as_ref()
    }
    /// Gets the preference for the Vote
    ///
    /// # Examples
    ///
    /// ```
    /// use election_core::Vote;
    /// let vote = Vote::new("Alice", 1);
    /// assert_eq!(vote.preference(), 1);
    /// ```
    pub const fn preference(&self) -> u32 {
        self.preference
    }
}

use std::fmt;

impl fmt::Display for Ballot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.votes.is_empty() {
            f.write_str("(no preferences)")?;
        }

        for (index, vote) in self.votes.iter().enumerate() {
            if index > 0 {
                f.write_str(" > ")?;
            }
            write!(f, "{}. {}", vote.preference(), vote.candidate())?;
        }

        Ok(())
    }
}

/// Wrapper to allow display of a slice of ballots
#[derive(Debug)]
pub struct DisplayBallots<'a>(pub &'a [Ballot]);

impl fmt::Display for DisplayBallots<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("(no ballots)");
        }

        for (index, ballot) in self.0.iter().enumerate() {
            if index > 0 {
                writeln!(f)?;
            }
            write!(f, "Ballot {}: {ballot}", index + 1)?;
        }
        writeln!(f)?;

        Ok(())
    }
}

/// helper macro to create ballots from comma seperated list of candidates
#[macro_export]
macro_rules! ballot {
        ($($candidate:expr),* $(,)?) => {{
            let mut preference = 0u32;

            $crate::Ballot::new(std::collections::BTreeSet::from([
                $(
                    {
                        preference += 1;
                        $crate::Vote::new($candidate, preference)
                    }
                ),*
            ]))
        }};
    }
