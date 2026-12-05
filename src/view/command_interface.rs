use std::fmt;
use std::io::{self, BufRead, Write};

use crate::controller::package_manager::PackageManager;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Install(String),
    Remove(String),
    List,
    History,
    Help,
    Exit,
}

#[derive(Debug, PartialEq, Eq)]
enum CommandParseError {
    UnknownCommand(String),
    MissingPackageName(String),
    UnexpectedArguments(String),
}

impl fmt::Display for CommandParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownCommand(command_name) => {
                write!(formatter, "Unknown command '{command_name}'")
            }
            Self::MissingPackageName(command_name) => {
                write!(formatter, "Missing package name after '{command_name}'")
            }
            Self::UnexpectedArguments(command_name) => {
                write!(formatter, "Unexpected arguments for '{command_name}'")
            }
        }
    }
}

pub struct CommandInterface {
    manager: PackageManager,
}

impl CommandInterface {
    pub fn new(manager: PackageManager) -> Self {
        Self { manager }
    }

    pub fn run(&mut self) -> io::Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();

        let mut reader = stdin.lock();
        let mut writer = stdout.lock();

        self.run_with_io(&mut reader, &mut writer)
    }

    pub fn run_with_io<R, W>(&mut self, reader: &mut R, writer: &mut W) -> io::Result<()>
    where
        R: BufRead,
        W: Write,
    {
        loop {
            write!(writer, "mini-npm> ")?;
            writer.flush()?;

            let mut input = String::new();

            match reader.read_line(&mut input) {
                Ok(0) => {
                    writeln!(writer)?;
                    break;
                }
                Ok(_) => {}
                Err(error) => {
                    writeln!(writer)?;
                    writeln!(writer, "Input error: {error}. Exiting.")?;
                    break;
                }
            }

            match parse_command(&input) {
                Ok(Some(command)) => {
                    if self.execute_command(command, reader, writer)? {
                        break;
                    }
                }
                Ok(None) => {}
                Err(error) => {
                    writeln!(writer, "Error: {error}")?;
                }
            }
        }

        Ok(())
    }

    fn execute_command<R, W>(
        &mut self,
        command: Command,
        reader: &mut R,
        writer: &mut W,
    ) -> io::Result<bool>
    where
        R: BufRead,
        W: Write,
    {
        match command {
            Command::Install(package_name) => self.install_package(&package_name, reader, writer),
            Command::Remove(package_name) => self.remove_package(&package_name, reader, writer),
            Command::List => {
                self.show_installed_packages(writer)?;
                Ok(false)
            }
            Command::History => {
                self.show_history(writer)?;
                Ok(false)
            }
            Command::Help => {
                Self::show_help(writer)?;
                Ok(false)
            }
            Command::Exit => {
                writeln!(writer, "Goodbye!")?;
                Ok(true)
            }
        }
    }

    fn read_confirmation<R, W>(
        reader: &mut R,
        writer: &mut W,
        prompt: &str,
    ) -> io::Result<Option<bool>>
    where
        R: BufRead,
        W: Write,
    {
        loop {
            write!(writer, "{prompt}")?;
            writer.flush()?;

            let mut input = String::new();

            match reader.read_line(&mut input) {
                Ok(0) => {
                    writeln!(writer)?;
                    writeln!(writer, "Input closed. Exiting.")?;
                    return Ok(None);
                }
                Ok(_) => {}
                Err(error) => {
                    writeln!(writer)?;
                    writeln!(writer, "Input error: {error}. Exiting.")?;
                    return Ok(None);
                }
            }

            match input.trim().to_ascii_lowercase().as_str() {
                "y" | "yes" => return Ok(Some(true)),
                "n" | "no" => return Ok(Some(false)),
                _ => {
                    writeln!(writer, "Please enter 'y' or 'n'.")?;
                }
            }
        }
    }

    fn write_package_section<W: Write>(
        writer: &mut W,
        title: &str,
        packages: &[String],
    ) -> io::Result<()> {
        writeln!(writer, "{title}")?;

        if packages.is_empty() {
            writeln!(writer, "  (none)")?;
        } else {
            writeln!(writer, "  {}", packages.join(", "))?;
        }

        writeln!(writer)?;

        Ok(())
    }

    fn install_package<R, W>(
        &mut self,
        package_name: &str,
        reader: &mut R,
        writer: &mut W,
    ) -> io::Result<bool>
    where
        R: BufRead,
        W: Write,
    {
        let plan = match self.manager.plan_install(package_name) {
            Ok(plan) => plan,
            Err(error) => {
                writeln!(writer, "Installation failed: {error}")?;
                return Ok(false);
            }
        };

        if !plan.has_changes() {
            writeln!(
                writer,
                "Package '{package_name}' and its dependencies are already installed."
            )?;
            return Ok(false);
        }

        let packages_to_install = plan
            .packages_to_install()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let packages_to_promote = plan
            .packages_to_promote()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let packages_already_installed = plan
            .packages_already_installed()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let mut already_installed = packages_already_installed;

        already_installed.extend(
            packages_to_promote
                .iter()
                .map(|package_name| format!("{package_name} (will be promoted to direct)")),
        );

        writeln!(writer)?;

        Self::write_package_section(writer, "Already installed:", &already_installed)?;

        Self::write_package_section(writer, "To be installed:", &packages_to_install)?;

        match Self::read_confirmation(reader, writer, "Proceed with installation? [y/n]: ")? {
            Some(true) => {
                if self.manager.apply_install(plan) {
                    writeln!(writer, "Installation completed successfully.")?;
                } else {
                    writeln!(writer, "No changes were applied.")?;
                }
            }
            Some(false) => {
                writeln!(writer, "Installation cancelled.")?;
            }
            None => return Ok(true),
        }

        Ok(false)
    }

    fn remove_package<R, W>(
        &mut self,
        package_name: &str,
        reader: &mut R,
        writer: &mut W,
    ) -> io::Result<bool>
    where
        R: BufRead,
        W: Write,
    {
        let plan = match self.manager.plan_removal(package_name) {
            Ok(plan) => plan,
            Err(error) => {
                writeln!(writer, "Removal failed: {error}")?;
                return Ok(false);
            }
        };

        let packages_to_remove = plan
            .packages_to_remove()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let packages_to_keep = plan
            .packages_to_keep()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        writeln!(writer)?;

        Self::write_package_section(writer, "To be removed:", &packages_to_remove)?;

        Self::write_package_section(writer, "Will remain:", &packages_to_keep)?;

        match Self::read_confirmation(reader, writer, "Proceed with removal? [y/n]: ")? {
            Some(true) => {
                if self.manager.apply_removal(plan) {
                    writeln!(writer, "Removal completed successfully.")?;
                } else {
                    writeln!(writer, "No changes were applied.")?;
                }
            }
            Some(false) => {
                writeln!(writer, "Removal cancelled.")?;
            }
            None => return Ok(true),
        }

        Ok(false)
    }

    fn show_installed_packages<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        let installed_store = self.manager.installed_store();

        let packages = installed_store
            .packages()
            .iter()
            .map(|package| {
                let installation_type = if package.is_direct() {
                    "Direct"
                } else {
                    "Dependency"
                };

                format!("{} ({installation_type})", package.name())
            })
            .collect::<Vec<_>>();

        writeln!(writer)?;

        Self::write_package_section(writer, "Installed packages:", &packages)
    }

    fn show_history<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        let history = self.manager.command_history();

        writeln!(writer)?;

        if history.is_empty() {
            writeln!(writer, "Command history is empty.")?;
            return Ok(());
        }

        writeln!(writer, "Command history:")?;

        for (index, command) in history.iter().enumerate() {
            writeln!(writer, "  {}. {command}", index + 1)?;
        }

        writeln!(writer)?;

        Ok(())
    }

    fn show_help<W: Write>(writer: &mut W) -> io::Result<()> {
        writeln!(
            writer,
            "Commands: install, remove, list, history, help, exit, quit"
        )?;

        writeln!(writer)?;

        writeln!(
            writer,
            "install <name> | remove <name> | list | history | help | exit | quit"
        )?;

        writeln!(writer)?;

        Ok(())
    }
}

fn parse_command(input: &str) -> Result<Option<Command>, CommandParseError> {
    let mut parts = input.split_whitespace();

    let Some(command_name) = parts.next() else {
        return Ok(None);
    };

    let command = match command_name {
        "install" | "remove" => {
            let package_name = parts
                .next()
                .ok_or_else(|| CommandParseError::MissingPackageName(command_name.to_owned()))?;

            if command_name == "install" {
                Command::Install(package_name.to_owned())
            } else {
                Command::Remove(package_name.to_owned())
            }
        }
        "list" => Command::List,
        "history" => Command::History,
        "help" => Command::Help,
        "exit" | "quit" => Command::Exit,
        _ => {
            return Err(CommandParseError::UnknownCommand(command_name.to_owned()));
        }
    };

    if parts.next().is_some() {
        return Err(CommandParseError::UnexpectedArguments(
            command_name.to_owned(),
        ));
    }

    Ok(Some(command))
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::Cursor;

    use crate::model::package_definition::PackageDefinition;
    use crate::model::package_registry::PackageRegistry;

    fn create_manager() -> PackageManager {
        let mut registry = PackageRegistry::new();

        for (name, dependencies) in [("app", vec!["ui"]), ("ui", vec!["core"]), ("core", vec![])] {
            registry
                .add_package(PackageDefinition {
                    name: name.to_owned(),
                    dependencies: dependencies.into_iter().map(str::to_owned).collect(),
                })
                .unwrap();
        }

        PackageManager::new(registry)
    }

    struct FailingReader {
        input: Cursor<&'static [u8]>,
    }

    impl FailingReader {
        fn new(input: &'static [u8]) -> Self {
            Self {
                input: Cursor::new(input),
            }
        }
    }

    impl std::io::Read for FailingReader {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            std::io::Read::read(&mut self.input, buffer)
        }
    }

    impl std::io::BufRead for FailingReader {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            let buffer = std::io::BufRead::fill_buf(&mut self.input)?;

            if buffer.is_empty() {
                Err(std::io::Error::other("simulated input failure"))
            } else {
                Ok(buffer)
            }
        }

        fn consume(&mut self, amount: usize) {
            std::io::BufRead::consume(&mut self.input, amount);
        }
    }

    #[test]
    fn exits_cleanly_when_reading_command_fails() {
        let mut interface = CommandInterface::new(create_manager());

        let mut reader = FailingReader::new(b"");
        let mut writer = Vec::new();

        let result = interface.run_with_io(&mut reader, &mut writer);

        let output = String::from_utf8(writer).unwrap();

        assert!(result.is_ok());
        assert!(output.contains("Input error: simulated input failure. Exiting."));
        assert!(interface.manager.installed_store().is_empty());
        assert!(interface.manager.command_history().is_empty());
    }

    #[test]
    fn exits_cleanly_when_reading_confirmation_fails() {
        let mut interface = CommandInterface::new(create_manager());

        let mut reader = FailingReader::new(b"install app\n");
        let mut writer = Vec::new();

        let result = interface.run_with_io(&mut reader, &mut writer);

        let output = String::from_utf8(writer).unwrap();

        assert!(result.is_ok());
        assert!(output.contains("Input error: simulated input failure. Exiting."));
        assert!(interface.manager.installed_store().is_empty());
        assert!(interface.manager.command_history().is_empty());
    }

    #[test]
    fn parses_install_command() {
        assert_eq!(
            parse_command("install app"),
            Ok(Some(Command::Install("app".to_owned())))
        );
    }

    #[test]
    fn parses_remove_command() {
        assert_eq!(
            parse_command("remove app"),
            Ok(Some(Command::Remove("app".to_owned())))
        );
    }

    #[test]
    fn parses_commands_without_arguments() {
        assert_eq!(parse_command("list"), Ok(Some(Command::List)));
        assert_eq!(parse_command("history"), Ok(Some(Command::History)));
        assert_eq!(parse_command("help"), Ok(Some(Command::Help)));
        assert_eq!(parse_command("exit"), Ok(Some(Command::Exit)));
        assert_eq!(parse_command("quit"), Ok(Some(Command::Exit)));
    }

    #[test]
    fn ignores_empty_input() {
        assert_eq!(parse_command(""), Ok(None));
        assert_eq!(parse_command("   "), Ok(None));
    }

    #[test]
    fn accepts_extra_whitespace_between_arguments() {
        assert_eq!(
            parse_command("  install   app  "),
            Ok(Some(Command::Install("app".to_owned())))
        );
    }

    #[test]
    fn rejects_install_without_package_name() {
        assert_eq!(
            parse_command("install"),
            Err(CommandParseError::MissingPackageName("install".to_owned()))
        );
    }

    #[test]
    fn rejects_remove_without_package_name() {
        assert_eq!(
            parse_command("remove"),
            Err(CommandParseError::MissingPackageName("remove".to_owned()))
        );
    }

    #[test]
    fn rejects_unexpected_arguments() {
        assert_eq!(
            parse_command("install app extra"),
            Err(CommandParseError::UnexpectedArguments("install".to_owned()))
        );

        assert_eq!(
            parse_command("list something"),
            Err(CommandParseError::UnexpectedArguments("list".to_owned()))
        );
    }

    #[test]
    fn rejects_unknown_commands() {
        assert_eq!(
            parse_command("update app"),
            Err(CommandParseError::UnknownCommand("update".to_owned()))
        );
    }

    #[test]
    fn runs_install_list_and_history_commands() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\ny\nlist\nhistory\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("Already installed:"));
        assert!(output.contains("To be installed:"));
        assert!(output.contains("Installation completed successfully."));
        assert!(output.contains("app (Direct)"));
        assert!(output.contains("ui (Dependency)"));
        assert!(output.contains("1. install app"));

        assert_eq!(interface.manager.installed_store().len(), 3);
        assert_eq!(interface.manager.command_history().len(), 1);
    }

    #[test]
    fn cancelling_install_does_not_change_state_or_history() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\nn\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("Installation cancelled."));
        assert!(interface.manager.installed_store().is_empty());
        assert!(interface.manager.command_history().is_empty());
    }

    #[test]
    fn runs_cascading_removal_command() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\ny\nremove app\ny\nlist\nhistory\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("To be removed:"));
        assert!(output.contains("Removal completed successfully."));
        assert!(output.contains("Installed packages:"));
        assert!(output.contains("  (none)"));

        assert!(interface.manager.installed_store().is_empty());

        assert_eq!(
            interface
                .manager
                .command_history()
                .iter()
                .collect::<Vec<_>>(),
            vec!["remove app", "install app"]
        );
    }

    #[test]
    fn cancelling_removal_preserves_installed_packages() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\ny\nremove app\nn\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("Removal cancelled."));
        assert_eq!(interface.manager.installed_store().len(), 3);
        assert_eq!(
            interface
                .manager
                .command_history()
                .iter()
                .collect::<Vec<_>>(),
            vec!["install app"]
        );
    }

    #[test]
    fn handles_empty_and_unknown_commands() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"\nunknown\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("Unknown command 'unknown'"));
        assert!(interface.manager.installed_store().is_empty());
    }

    #[test]
    fn exits_cleanly_when_input_reaches_eof() {
        let mut interface = CommandInterface::new(create_manager());

        let mut reader = Cursor::new(b"");
        let mut writer = Vec::new();

        let result = interface.run_with_io(&mut reader, &mut writer);

        assert!(result.is_ok());
        assert!(interface.manager.installed_store().is_empty());
    }

    #[test]
    fn exits_cleanly_when_input_reaches_eof_during_confirmation() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        let result = interface.run_with_io(&mut reader, &mut writer);

        let output = String::from_utf8(writer).unwrap();

        assert!(result.is_ok());
        assert!(output.contains("Input closed. Exiting."));
        assert!(interface.manager.installed_store().is_empty());
        assert!(interface.manager.command_history().is_empty());
    }

    #[test]
    fn retries_confirmation_after_invalid_input() {
        let mut interface = CommandInterface::new(create_manager());

        let input = b"install app\nmaybe\ny\nexit\n";
        let mut reader = Cursor::new(input);
        let mut writer = Vec::new();

        interface.run_with_io(&mut reader, &mut writer).unwrap();

        let output = String::from_utf8(writer).unwrap();

        assert!(output.contains("Please enter 'y' or 'n'."));
        assert!(output.contains("Installation completed successfully."));
        assert_eq!(interface.manager.installed_store().len(), 3);
        assert_eq!(interface.manager.command_history().len(), 1);
    }
}
