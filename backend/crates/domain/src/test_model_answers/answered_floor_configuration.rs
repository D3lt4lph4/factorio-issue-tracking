use super::asked_floor_configuration::AskedFloorConfiguration;
use super::configuration_verdict::ConfigurationVerdict;
use super::work_item_answer::{WorkItemAnswer, parse_grouped_answers};

/// One configuration with everything the model answers about it.
pub struct AnsweredFloorConfiguration {
    pub asked_floor_configuration: AskedFloorConfiguration,
    pub verdict: ConfigurationVerdict,
    /// `None` when the model refuses the configuration: it is never in force, so no work item is asked about.
    pub work_item_answers: Option<WorkItemAnswers>,
}

/// The answers for each work item of the file, in the order of the work items.
pub struct WorkItemAnswers {
    pub chosen_main_labels: Vec<WorkItemAnswer>,
    pub keys_of_holding_lines: Vec<WorkItemAnswer>,
}

impl AnsweredFloorConfiguration {
    /// `columns` are those after the word `configuration`.
    pub fn parse(columns: &[&str], work_item_count: usize) -> AnsweredFloorConfiguration {
        let [lines, main_label_priority, verdict, answers @ ..]: &[&str] = columns else {
            panic!("a configuration needs its lines, its priority and a verdict: {columns:?}");
        };
        let verdict: ConfigurationVerdict = ConfigurationVerdict::parse(verdict);
        let work_item_answers: Option<WorkItemAnswers> = match (&verdict, answers) {
            (ConfigurationVerdict::Accepted, [chosen_main_labels, keys_of_holding_lines]) => {
                Some(WorkItemAnswers {
                    chosen_main_labels: parse_grouped_answers(chosen_main_labels, work_item_count),
                    keys_of_holding_lines: parse_grouped_answers(
                        keys_of_holding_lines,
                        work_item_count,
                    ),
                })
            }
            (ConfigurationVerdict::Refused { .. }, []) => None,
            _ => panic!(
                "only an accepted configuration has answers about work items, and has two columns of them: {columns:?}"
            ),
        };
        AnsweredFloorConfiguration {
            asked_floor_configuration: AskedFloorConfiguration::parse(lines, main_label_priority),
            verdict,
            work_item_answers,
        }
    }
}
