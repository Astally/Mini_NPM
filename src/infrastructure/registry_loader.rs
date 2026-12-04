use crate::model::package_definition::PackageDefinition;
use crate::model::package_registry::{PackageRegistry, RegistryError};

use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub enum RegistryLoadError {
    Io(io::Error),
    InvalidJson(serde_json::Error),
    InvalidFormat(String),
    Registry(RegistryError),
}

impl fmt::Display for RegistryLoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => {
                write!(formatter, "Failed to read registry file: {error}")
            }
            Self::InvalidJson(error) => {
                write!(formatter, "Invalid JSON: {error}")
            }
            Self::InvalidFormat(message) => {
                write!(formatter, "Invalid registry format: {message}")
            }
            Self::Registry(error) => {
                write!(formatter, "Registry error: {error}")
            }
        }
    }
}

impl Error for RegistryLoadError {}

pub fn load_from_file(file_path: &Path) -> Result<PackageRegistry, RegistryLoadError> {
    let json_content = fs::read_to_string(file_path).map_err(RegistryLoadError::Io)?;

    let json: serde_json::Value =
        serde_json::from_str(&json_content).map_err(RegistryLoadError::InvalidJson)?;

    let packages = json.as_object().ok_or_else(|| {
        RegistryLoadError::InvalidFormat("Registry must be a JSON object".to_owned())
    })?;

    let mut registry = PackageRegistry::new();

    for (package_name, dependency_values) in packages {
        let dependency_values = dependency_values.as_array().ok_or_else(|| {
            RegistryLoadError::InvalidFormat(format!(
                "Dependencies of '{package_name}' must be an array"
            ))
        })?;

        let mut dependencies = Vec::new();

        for dependency_value in dependency_values {
            let dependency = dependency_value.as_str().ok_or_else(|| {
                RegistryLoadError::InvalidFormat(format!(
                    "Dependencies of '{package_name}' must be strings"
                ))
            })?;

            dependencies.push(dependency.to_owned());
        }

        let package = PackageDefinition {
            name: package_name.clone(),
            dependencies,
        };

        registry
            .add_package(package)
            .map_err(RegistryLoadError::Registry)?;
    }

    Ok(registry)
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs;
    use std::path::PathBuf;

    fn create_temporary_file(file_name: &str, content: &str) -> PathBuf {
        let file_path =
            std::env::temp_dir().join(format!("mini_npm_{file_name}_{}.json", std::process::id()));

        fs::write(&file_path, content).unwrap();

        file_path
    }

    #[test]
    fn loads_project_registry() {
        let file_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("data")
            .join("registry.json");

        let registry = load_from_file(&file_path).unwrap();

        assert_eq!(registry.len(), 7);

        let app_package = registry.get_package("app").unwrap();

        assert_eq!(
            app_package.dependencies,
            vec!["ui".to_owned(), "net".to_owned()]
        );

        assert!(registry.contains_package("logger"));
    }

    #[test]
    fn invalid_json_returns_error() {
        let file_path = create_temporary_file("invalid_json", r#"{"app": ["ui", ]}"#);

        let result = load_from_file(&file_path);

        fs::remove_file(&file_path).unwrap();

        assert!(matches!(result, Err(RegistryLoadError::InvalidJson(_))));
    }

    #[test]
    fn invalid_registry_format_returns_error() {
        let file_path = create_temporary_file("invalid_format", r#"{"app": ["ui", 123]}"#);

        let result = load_from_file(&file_path);

        fs::remove_file(&file_path).unwrap();

        assert!(matches!(result, Err(RegistryLoadError::InvalidFormat(_))));
    }

    #[test]
    fn missing_file_returns_error() {
        let file_path =
            std::env::temp_dir().join(format!("mini_npm_missing_{}.json", std::process::id()));

        let _ = fs::remove_file(&file_path);

        let result = load_from_file(&file_path);

        assert!(matches!(result, Err(RegistryLoadError::Io(_))));
    }
}
