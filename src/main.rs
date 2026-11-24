//! The main binary of the sorting program

use std::error::Error;
use std::fmt;

use stv_core::{
    counting::{Count, approval_count, boda_count, dowdall_count, stv_count},
    quota::exact_droop,
};
use stv_parse::sheets::{Election, load_ballots};

#[derive(Debug)]
struct ElectionResult {
    election: Election,
    approval: Count<u32>,
    boda: Count<u32>,
    dowdall: Count<f32>,
    stv: Vec<Count<u32>>,
}

impl fmt::Display for ElectionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.election)?;
        writeln!(f, "\nApproval voting")?;
        write!(f, "{}", self.approval)?;

        writeln!(f, "\nBorda count")?;
        write!(f, "{}", self.boda)?;

        writeln!(f, "\nDowdall count")?;
        write!(f, "{:.3}", self.dowdall)?;

        writeln!(f, "\nSTV")?;
        if self.stv.is_empty() {
            writeln!(f, "  (no rounds)")?;
        }

        for (index, count) in self.stv.iter().enumerate() {
            writeln!(f, "")?;
            writeln!(f, "  Round {}", index + 1)?;
            write!(f, "{count}")?;
        }

        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let elections = load_ballots("./ballots.csv")?;

    for (election, ballots) in elections {
        let mut mutable_ballots = ballots.clone();
        let approval = approval_count(&ballots);
        let boda = boda_count(&ballots);
        let dowdall = dowdall_count(&ballots);
        let stv = stv_count(&mut mutable_ballots, 1, exact_droop)?;
        let result = ElectionResult {
            election,
            approval,
            boda,
            dowdall,
            stv,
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
