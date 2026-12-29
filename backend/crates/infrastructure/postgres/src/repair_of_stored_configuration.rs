use std::fmt;

/// How the owner repairs, in the database, a stored configuration that has a fault, which the program does not start on:
/// one of two statements, then a new start.
#[derive(Debug)]
pub struct RepairOfStoredConfiguration {
    /// The number of the faulty configuration.
    pub saved_id: i64,
}

impl RepairOfStoredConfiguration {
    /// Saves a copy as the newest configuration, with one text of its document in place of another wherever that one is
    /// written; the faulty one stays in the history.
    pub fn statement_saving_a_corrected_copy(
        &self,
        wrong_text: &str,
        corrected_text: &str,
    ) -> String {
        format!(
            "INSERT INTO floor_configuration (document) SELECT replace(document::text, {}, {})::json FROM floor_configuration WHERE id = {};",
            sql_text(wrong_text),
            sql_text(corrected_text),
            self.saved_id
        )
    }

    /// The configuration saved before it is in force again; without one, the next start imports `factory.yaml`.
    pub fn statement_going_back(&self) -> String {
        format!(
            "DELETE FROM floor_configuration WHERE id = {};",
            self.saved_id
        )
    }

    fn statement_showing_the_document(&self) -> String {
        format!(
            "SELECT document FROM floor_configuration WHERE id = {};",
            self.saved_id
        )
    }
}

impl fmt::Display for RepairOfStoredConfiguration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The program does not start on it. Repair it in the database, in one of two ways, then start again.\n\
             1. Save a corrected copy. See what is stored, then replace what is wrong:\n   {}\n   {}\n\
             2. Go back to the configuration saved before it, or to `factory.yaml` when there is none. This one is lost:\n   {}",
            self.statement_showing_the_document(),
            self.statement_saving_a_corrected_copy("WRONG TEXT", "CORRECTED TEXT"),
            self.statement_going_back()
        )
    }
}

fn sql_text(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}
