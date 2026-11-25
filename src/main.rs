//! The main binary of the sorting program

use std::error::Error;
use std::fmt;

use stv_core::{
    DisplayBallots,
    counting::{Count, PreferenceCount, dowdall_count},
};
use stv_parse::sheets::{Election, load_ballots};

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

#[cfg(test)]
mod test {
    use stv_core::counting::stv_count;
    use stv_core::quota::exact_droop;
    use stv_parse::parse_ballots;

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
    fn test_parsing_and_counting() {
        let mut ballots = parse_ballots(TEST_BALLOTS);
        let counts = stv_count(&mut ballots, 1, exact_droop);
        dbg!(counts.expect("Should have a count"));
    }
}
