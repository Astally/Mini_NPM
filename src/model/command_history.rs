use crate::data_structures::linked_list::LinkedList;

#[derive(Debug, Default)]
pub struct CommandHistory {
    commands: LinkedList<String>,
}

impl CommandHistory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_successful_command(&mut self, command: impl Into<String>) {
        self.commands.push_front(command.into());
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.commands.iter().map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_history_is_empty() {
        let history = CommandHistory::new();

        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
    }

    #[test]
    fn records_commands_from_newest_to_oldest() {
        let mut history = CommandHistory::new();

        history.record_successful_command("install app");
        history.record_successful_command("install logger");
        history.record_successful_command("remove app");

        let commands = history.iter().collect::<Vec<_>>();

        assert_eq!(
            commands,
            vec!["remove app", "install logger", "install app"]
        );
        assert_eq!(history.len(), 3);
    }

    #[test]
    fn iterating_does_not_remove_commands() {
        let mut history = CommandHistory::new();

        history.record_successful_command("install app");
        history.record_successful_command("remove app");

        let first_read = history.iter().collect::<Vec<_>>();
        let second_read = history.iter().collect::<Vec<_>>();

        assert_eq!(first_read, second_read);
        assert_eq!(history.len(), 2);
    }

    #[test]
    fn records_owned_strings() {
        let mut history = CommandHistory::new();

        history.record_successful_command(String::from("install app"));

        assert_eq!(history.iter().collect::<Vec<_>>(), vec!["install app"]);
    }
}
