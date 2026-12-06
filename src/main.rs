//! The main binary of the sorting program

use std::error::Error;
use std::fmt;

use election as _;
use election_core::{
    DisplayBallots,
    counting::{Count, PreferenceCount, dowdall_count},
};
use election_parse::sheets::{Election, load_ballots};

#[derive(Debug)]
struct ElectionResult<'a> {
    election: Election,
    preference_counts: PreferenceCount,
    votes: DisplayBallots<'a>,
    dowdall: Count<f32>,
}

impl<'a> fmt::Display for ElectionResult<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.election)?;

        writeln!(f, "\nBallots")?;
        write!(f, "{}", self.votes)?;

        writeln!(f, "\nPreferenceCounts")?;
        writeln!(f, "{}", self.preference_counts)?;

        writeln!(f, "\nDowdall count")?;
        write!(f, "{:.3}", self.dowdall)?;

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let elections = load_ballots("./ballots.csv")?;

    for (election, ballots) in elections {
        let dowdall = dowdall_count(&ballots);
        let preference_counts = PreferenceCount::from_ballots(&ballots);
        let result = ElectionResult {
            election,
            preference_counts,
            votes: DisplayBallots(&ballots),
            dowdall,
        };
        println!("{result}");
    }

    Ok(())
}
