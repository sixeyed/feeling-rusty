use l4_race_results::Runner;

/// The field for the club 10k, in bib order. Bibs 102 and 106 didn't
/// finish, and 103 and 105 crossed the line together.
pub fn field() -> Vec<Runner> {
    vec![
        Runner::new(101, "Ana Lima", "Riverside Harriers", Some(1865)),
        Runner::new(102, "Ben Okafor", "Hill Striders", None),
        Runner::new(103, "Cara Doyle", "Riverside Harriers", Some(1702)),
        Runner::new(104, "Dev Patel", "Canal Runners", Some(2210)),
        Runner::new(105, "Eve Marsh", "Hill Striders", Some(1702)),
        Runner::new(106, "Finn Walsh", "Canal Runners", None),
        Runner::new(107, "Gus Moreno", "Riverside Harriers", Some(2484)),
    ]
}
