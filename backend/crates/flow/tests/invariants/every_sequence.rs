/// Every way to write that many of the choices one after the other, the same choice several times included.
pub fn every_sequence<Choice: Clone>(choices: &[Choice], length: usize) -> Vec<Vec<Choice>> {
    let mut sequences: Vec<Vec<Choice>> = vec![vec![]];
    for _ in 0..length {
        sequences = sequences
            .iter()
            .flat_map(|sequence: &Vec<Choice>| {
                choices
                    .iter()
                    .map(|choice: &Choice| followed_by(sequence, choice))
            })
            .collect();
    }
    sequences
}

/// Every sequence of at least `shortest_length` and at most `longest_length` choices, the shorter ones first.
pub fn every_sequence_of_lengths<Choice: Clone>(
    choices: &[Choice],
    shortest_length: usize,
    longest_length: usize,
) -> Vec<Vec<Choice>> {
    (shortest_length..=longest_length)
        .flat_map(|length: usize| every_sequence(choices, length))
        .collect()
}

/// Every choice taken or left, the taken ones in the order given.
pub fn every_subset<Choice: Clone>(choices: &[Choice]) -> Vec<Vec<Choice>> {
    let mut subsets: Vec<Vec<Choice>> = vec![vec![]];
    for choice in choices {
        let subsets_with_choice: Vec<Vec<Choice>> = subsets
            .iter()
            .map(|subset: &Vec<Choice>| followed_by(subset, choice))
            .collect();
        subsets.extend(subsets_with_choice);
    }
    subsets
}

fn followed_by<Choice: Clone>(sequence: &[Choice], choice: &Choice) -> Vec<Choice> {
    let mut longer_sequence: Vec<Choice> = sequence.to_vec();
    longer_sequence.push(choice.clone());
    longer_sequence
}
