use mini_npm::infrastructure::registry_loader::load_from_file;
use std::path::Path;

fn main() {
    let registry_path = Path::new("data/registry.json");

    match load_from_file(registry_path) {
        Ok(registry) => {
            println!("Registry loaded successfully.");
            println!("Number of packages: {}", registry.len());

            for package in registry.packages() {
                println!("- {}", package.name);
            }
        }
        Err(error) => {
            eprintln!("Failed to load registry: {error}");
        }
    }
}
