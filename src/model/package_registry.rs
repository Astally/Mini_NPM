use super::package_definition::PackageDefinition;
use std::error::Error;
use std::fmt;

#[derive(Debug, Default)]
pub struct PackageRegistry {
    packages: Vec<PackageDefinition>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistryError {
    DuplicatePackageName(String),
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicatePackageName(package_name) => {
                write!(
                    formatter,
                    "Package '{package_name}' already exists in the registry"
                )
            }
        }
    }
}

impl Error for RegistryError {}

impl PackageRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_package(&mut self, package: PackageDefinition) -> Result<(), RegistryError> {
        if self.contains_package(&package.name) {
            return Err(RegistryError::DuplicatePackageName(package.name));
        }

        self.packages.push(package);

        Ok(())
    }

    pub fn get_package(&self, package_name: &str) -> Option<&PackageDefinition> {
        self.packages
            .iter()
            .find(|package| package.name.as_str() == package_name)
    }

    pub fn contains_package(&self, package_name: &str) -> bool {
        self.get_package(package_name).is_some()
    }

    pub fn len(&self) -> usize {
        self.packages.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packages.is_empty()
    }

    pub fn packages(&self) -> &[PackageDefinition] {
        &self.packages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_package(name: &str, dependencies: &[&str]) -> PackageDefinition {
        PackageDefinition {
            name: name.to_owned(),
            dependencies: dependencies
                .iter()
                .map(|dependency| (*dependency).to_owned())
                .collect(),
        }
    }

    #[test]
    fn new_registry_is_empty() {
        let registry = PackageRegistry::new();

        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn add_package_stores_definition() {
        let mut registry = PackageRegistry::new();

        let package = create_package("app", &["ui", "net"]);

        registry.add_package(package.clone()).unwrap();

        assert_eq!(registry.get_package("app"), Some(&package));
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn get_package_returns_none_for_unknown_name() {
        let registry = PackageRegistry::new();

        assert_eq!(registry.get_package("unknown"), None);
    }

    #[test]
    fn contains_package_reports_presence() {
        let mut registry = PackageRegistry::new();

        registry.add_package(create_package("app", &[])).unwrap();

        assert!(registry.contains_package("app"));
        assert!(!registry.contains_package("unknown"));
    }

    #[test]
    fn duplicate_package_names_are_rejected() {
        let mut registry = PackageRegistry::new();

        registry
            .add_package(create_package("app", &["ui"]))
            .unwrap();

        let result = registry.add_package(create_package("app", &["net"]));

        assert_eq!(
            result,
            Err(RegistryError::DuplicatePackageName("app".to_owned()))
        );

        assert_eq!(registry.len(), 1);
        assert_eq!(
            registry.get_package("app").unwrap().dependencies,
            vec!["ui".to_owned()]
        );
    }

    #[test]
    fn package_without_dependencies_can_be_added() {
        let mut registry = PackageRegistry::new();

        let result = registry.add_package(create_package("core", &[]));

        assert!(result.is_ok());
        assert!(registry.contains_package("core"));
    }

    #[test]
    fn package_with_undefined_dependency_can_be_registered() {
        let mut registry = PackageRegistry::new();

        let package = create_package("broken", &["ghost"]);

        let result = registry.add_package(package);

        assert!(result.is_ok());
        assert!(registry.contains_package("broken"));
    }

    #[test]
    fn packages_returns_all_registered_packages() {
        let mut registry = PackageRegistry::new();

        registry.add_package(create_package("app", &[])).unwrap();
        registry.add_package(create_package("ui", &[])).unwrap();

        assert_eq!(registry.packages().len(), 2);
    }
}
