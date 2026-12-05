use mini_npm::controller::package_manager::PackageManager;
use mini_npm::infrastructure::registry_loader::load_from_file;
use mini_npm::view::command_interface::CommandInterface;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let registry_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join("registry.json");

    let registry = match load_from_file(&registry_path) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("Failed to load registry: {error}");
            return ExitCode::FAILURE;
        }
    };

    let manager = PackageManager::new(registry);
    let mut interface = CommandInterface::new(manager);

    match interface.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Command interface error: {error}");
            ExitCode::FAILURE
        }
    }
}
