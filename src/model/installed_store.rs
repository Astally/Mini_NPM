use super::installed_package::{InstallationType, InstalledPackage};

#[derive(Debug, Default)]
pub struct InstalledStore {
    packages: Vec<InstalledPackage>,
}

impl InstalledStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn install_package(&mut self, package_name: &str, installation_type: InstallationType) {
        if let Some(installed_package) = self
            .packages
            .iter_mut()
            .find(|package| package.name() == package_name)
        {
            if installation_type == InstallationType::Direct {
                installed_package.mark_as_direct();
            }

            return;
        }

        self.packages.push(InstalledPackage::new(
            package_name.to_owned(),
            installation_type,
        ));
    }

    pub fn remove_package(&mut self, package_name: &str) -> Option<InstalledPackage> {
        let package_index = self
            .packages
            .iter()
            .position(|package| package.name() == package_name)?;

        Some(self.packages.remove(package_index))
    }

    pub fn get_package(&self, package_name: &str) -> Option<&InstalledPackage> {
        self.packages
            .iter()
            .find(|package| package.name() == package_name)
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

    pub fn packages(&self) -> &[InstalledPackage] {
        &self.packages
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_store_is_empty() {
        let store = InstalledStore::new();

        assert!(store.is_empty());
        assert_eq!(store.len(), 0);
    }

    #[test]
    fn install_direct_package_stores_direct_status() {
        let mut store = InstalledStore::new();

        store.install_package("app", InstallationType::Direct);

        let package = store.get_package("app").unwrap();

        assert!(package.is_direct());
        assert_eq!(package.installation_type(), InstallationType::Direct);
    }

    #[test]
    fn install_dependency_stores_dependency_status() {
        let mut store = InstalledStore::new();

        store.install_package("ui", InstallationType::Dependency);

        let package = store.get_package("ui").unwrap();

        assert!(!package.is_direct());
        assert_eq!(package.installation_type(), InstallationType::Dependency);
    }

    #[test]
    fn installing_same_package_twice_does_not_create_duplicates() {
        let mut store = InstalledStore::new();

        store.install_package("app", InstallationType::Direct);
        store.install_package("app", InstallationType::Direct);

        assert_eq!(store.len(), 1);
    }

    #[test]
    fn installing_dependency_directly_promotes_it_to_direct() {
        let mut store = InstalledStore::new();

        store.install_package("ui", InstallationType::Dependency);
        store.install_package("ui", InstallationType::Direct);

        let package = store.get_package("ui").unwrap();

        assert_eq!(store.len(), 1);
        assert!(package.is_direct());
    }

    #[test]
    fn installing_direct_package_as_dependency_does_not_downgrade_it() {
        let mut store = InstalledStore::new();

        store.install_package("ui", InstallationType::Direct);
        store.install_package("ui", InstallationType::Dependency);

        let package = store.get_package("ui").unwrap();

        assert_eq!(store.len(), 1);
        assert!(package.is_direct());
    }

    #[test]
    fn remove_existing_package_removes_it_from_store() {
        let mut store = InstalledStore::new();

        store.install_package("app", InstallationType::Direct);

        let removed_package = store.remove_package("app");

        assert_eq!(removed_package.unwrap().name(), "app");
        assert!(store.is_empty());
    }

    #[test]
    fn remove_unknown_package_returns_none() {
        let mut store = InstalledStore::new();

        let result = store.remove_package("unknown");

        assert_eq!(result, None);
    }

    #[test]
    fn contains_package_reports_presence() {
        let mut store = InstalledStore::new();

        store.install_package("app", InstallationType::Direct);

        assert!(store.contains_package("app"));
        assert!(!store.contains_package("unknown"));
    }

    #[test]
    fn packages_returns_all_installed_packages() {
        let mut store = InstalledStore::new();

        store.install_package("app", InstallationType::Direct);
        store.install_package("ui", InstallationType::Dependency);

        assert_eq!(store.packages().len(), 2);
    }
}
