//! The main binary of the sorting program

#[cfg(feature = "parse")]
use stv_parse::parse_ballots;

fn main() {
    todo!();
}

#[cfg(test)]
mod test {
    use stv_core::count;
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
        let counts = count(&mut ballots, 1, exact_droop);
        dbg!(counts.expect("Should have a count"));
    }
}
