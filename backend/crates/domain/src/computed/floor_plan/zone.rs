use std::fmt;

use serde::Serialize;
use ts_rs::TS;

const ALPHABET_LETTER_COUNT: u32 = 26;

/// A cell of the grid laid over the floor, in which one factory stands. It is written as in a spreadsheet: letters
/// for the column (A, B, ... Z, AA, AB, ...), then a number for the row, for example `B2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, TS)]
#[ts(export)]
pub struct Zone {
    /// Counted from 1 at the left: 1 is written `A`, 27 is written `AA`.
    pub column_number: u32,
    /// Counted from 1 at the top.
    pub row_number: u32,
}

impl Zone {
    /// Reads `B2`, or `b2`; `None` when the text is not letters followed by a number of at least 1.
    pub fn from_name(zone_name: &str) -> Option<Self> {
        let letters_length: usize = zone_name
            .find(|character: char| !character.is_ascii_alphabetic())
            .unwrap_or(zone_name.len());
        let (column_letters, row_digits): (&str, &str) = zone_name.split_at(letters_length);
        // Checked here because parsing a number would also accept a sign, as in `B+2`.
        if !row_digits
            .chars()
            .all(|character: char| character.is_ascii_digit())
        {
            return None;
        }
        let column_number: u32 = column_number_of(column_letters)?;
        let row_number: u32 = row_digits.parse().ok()?;
        if column_number < 1 || row_number < 1 {
            return None;
        }
        Some(Self {
            column_number,
            row_number,
        })
    }
}

impl fmt::Display for Zone {
    /// Writes `B2`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}{}",
            column_letters_of(self.column_number),
            self.row_number
        )
    }
}

/// `B` gives 2, no letter gives 0; `None` when the number is too large to be held.
fn column_number_of(column_letters: &str) -> Option<u32> {
    let mut column_number: u32 = 0;
    for letter in column_letters.bytes() {
        let place_in_alphabet: u32 = u32::from(letter.to_ascii_uppercase() - b'A') + 1;
        column_number = column_number
            .checked_mul(ALPHABET_LETTER_COUNT)?
            .checked_add(place_in_alphabet)?;
    }
    Some(column_number)
}

/// 2 gives `B`, 27 gives `AA`.
fn column_letters_of(column_number: u32) -> String {
    let mut letters_from_last: Vec<char> = Vec::new();
    let mut remaining_column_number: u32 = column_number;
    while remaining_column_number > 0 {
        let letter_index: u32 = (remaining_column_number - 1) % ALPHABET_LETTER_COUNT;
        letters_from_last.extend(('A'..='Z').nth(letter_index as usize));
        remaining_column_number = (remaining_column_number - 1) / ALPHABET_LETTER_COUNT;
    }
    letters_from_last.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_name_the_column_of_a_zone_before_the_number_of_its_row() {
        assert_eq!(
            Zone::from_name("B12"),
            Some(Zone {
                column_number: 2,
                row_number: 12
            })
        );
    }

    #[test]
    fn the_column_after_z_is_read_as_aa() {
        assert_eq!(
            Zone::from_name("AA1"),
            Some(Zone {
                column_number: 27,
                row_number: 1
            })
        );
    }

    #[test]
    fn a_zone_in_small_letters_is_the_one_in_capitals() {
        assert_eq!(Zone::from_name("b2"), Zone::from_name("B2"));
    }

    #[test]
    fn a_zone_is_written_the_way_it_is_read() {
        for zone_name in ["A1", "B2", "Z9", "AA1", "AZ10", "BA3", "ZZ1", "AAA7"] {
            assert_eq!(Zone::from_name(zone_name).unwrap().to_string(), zone_name);
        }
    }

    #[test]
    fn a_text_that_is_not_letters_then_a_number_is_no_zone() {
        for text in ["", "A", "1", "1A", "A1B", "A 1", "A-1", "A+1", "É1"] {
            assert_eq!(Zone::from_name(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_zone_has_no_row_zero() {
        assert_eq!(Zone::from_name("A0"), None);
    }

    #[test]
    fn a_zone_too_far_to_be_counted_is_no_zone() {
        for text in ["AAAAAAAAAA1", "A99999999999"] {
            assert_eq!(Zone::from_name(text), None, "{text:?}");
        }
    }
}
