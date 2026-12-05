use super::dependency_resolver::{DependencyResolver, RemovalError, RemovalPlan, ResolutionError};
use crate::data_structures::linked_list::LinkedList;
use crate::model::command_history::CommandHistory;
use crate::model::installed_package::InstallationType;
use crate::model::installed_store::InstalledStore;
use crate::model::package_registry::PackageRegistry;

#[derive(Debug)]
pub struct InstallPlan {
    requested_package: String,
    packages_to_install: LinkedList<String>,
    packages_to_promote: LinkedList<String>,
    packages_already_installed: LinkedList<String>,
}

impl InstallPlan {
    pub fn requested_package(&self) -> &str {
        &self.requested_package
    }

    pub fn packages_to_install(&self) -> impl Iterator<Item = &str> {
        self.packages_to_install.iter().map(String::as_str)
    }

    pub fn packages_to_promote(&self) -> impl Iterator<Item = &str> {
        self.packages_to_promote.iter().map(String::as_str)
    }

    pub fn has_changes(&self) -> bool {
        !self.packages_to_install.is_empty() || !self.packages_to_promote.is_empty()
    }

    pub fn packages_already_installed(&self) -> impl Iterator<Item = &str> {
        self.packages_already_installed.iter().map(String::as_str)
    }
}

pub struct PackageManager {
    registry: PackageRegistry,
    installed_store: InstalledStore,
    command_history: CommandHistory,
    resolver: DependencyResolver,
}

impl PackageManager {
    pub fn new(registry: PackageRegistry) -> Self {
        Self {
            registry,
            installed_store: InstalledStore::new(),
            command_history: CommandHistory::new(),
            resolver: DependencyResolver::new(),
        }
    }

    pub fn registry(&self) -> &PackageRegistry {
        &self.registry
    }

    pub fn installed_store(&self) -> &InstalledStore {
        &self.installed_store
    }

    pub fn command_history(&self) -> &CommandHistory {
        &self.command_history
    }

    pub fn plan_install(&self, package_name: &str) -> Result<InstallPlan, ResolutionError> {
        let resolution_order = self
            .resolver
            .resolve_install_order(&self.registry, package_name)?;

        let mut packages_to_install = Vec::new();
        let mut packages_to_promote = Vec::new();
        let mut packages_already_installed = Vec::new();

        for resolved_name in resolution_order.iter() {
            match self.installed_store.get_package(resolved_name) {
                Some(installed_package) => {
                    if resolved_name.as_str() == package_name && !installed_package.is_direct() {
                        packages_to_promote.push(resolved_name.clone());
                    } else {
                        packages_already_installed.push(resolved_name.clone());
                    }
                }
                None => packages_to_install.push(resolved_name.clone()),
            }
        }

        Ok(InstallPlan {
            requested_package: package_name.to_owned(),
            packages_to_install: Self::ordered_linked_list(packages_to_install),
            packages_to_promote: Self::ordered_linked_list(packages_to_promote),
            packages_already_installed: Self::ordered_linked_list(packages_already_installed),
        })
    }

    pub fn apply_install(&mut self, plan: InstallPlan) -> bool {
        let mut state_changed = false;

        for package_name in plan.packages_to_install.iter() {
            let installation_type = if package_name == &plan.requested_package {
                InstallationType::Direct
            } else {
                InstallationType::Dependency
            };

            let requires_change = match self.installed_store.get_package(package_name) {
                Some(installed_package) => {
                    installation_type == InstallationType::Direct && !installed_package.is_direct()
                }
                None => true,
            };

            self.installed_store
                .install_package(package_name, installation_type);

            state_changed |= requires_change;
        }

        for package_name in plan.packages_to_promote.iter() {
            let requires_change = self
                .installed_store
                .get_package(package_name)
                .is_some_and(|installed_package| !installed_package.is_direct());

            if requires_change {
                self.installed_store
                    .install_package(package_name, InstallationType::Direct);

                state_changed = true;
            }
        }

        if state_changed {
            self.command_history
                .record_successful_command(format!("install {}", plan.requested_package));
        }

        state_changed
    }

    pub fn plan_removal(&self, package_name: &str) -> Result<RemovalPlan, RemovalError> {
        self.resolver
            .plan_removal(&self.registry, &self.installed_store, package_name)
    }

    pub fn apply_removal(&mut self, plan: RemovalPlan) -> bool {
        let requested_package = plan.requested_package().to_owned();

        let packages_to_remove = plan
            .packages_to_remove()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        let mut state_changed = false;

        for package_name in packages_to_remove {
            if self.installed_store.remove_package(&package_name).is_some() {
                state_changed = true;
            }
        }

        if state_changed {
            self.command_history
                .record_successful_command(format!("remove {requested_package}"));
        }

        state_changed
    }

    fn ordered_linked_list(package_names: Vec<String>) -> LinkedList<String> {
        let mut ordered_packages = LinkedList::new();

        for package_name in package_names.into_iter().rev() {
            ordered_packages.push_front(package_name);
        }

        ordered_packages
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::package_definition::PackageDefinition;

    fn create_registry(entries: &[(&str, &[&str])]) -> PackageRegistry {
        let mut registry = PackageRegistry::new();

        for (name, dependencies) in entries {
            registry
                .add_package(PackageDefinition {
                    name: (*name).to_owned(),
                    dependencies: dependencies
                        .iter()
                        .map(|dependency| (*dependency).to_owned())
                        .collect(),
                })
                .unwrap();
        }

        registry
    }

    fn install_package(manager: &mut PackageManager, package_name: &str) {
        let plan = manager.plan_install(package_name).unwrap();
        manager.apply_install(plan);
    }

    #[test]
    fn plans_installation_in_dependency_order_without_changing_store() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let manager = PackageManager::new(registry);

        let plan = manager.plan_install("app").unwrap();

        assert_eq!(
            plan.packages_to_install().collect::<Vec<_>>(),
            vec!["core", "ui", "app"]
        );
        assert_eq!(plan.packages_to_promote().count(), 0);
        assert!(plan.has_changes());
        assert!(manager.installed_store().is_empty());
        assert!(manager.command_history().is_empty());
    }

    #[test]
    fn applies_installation_and_records_one_command() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let mut manager = PackageManager::new(registry);

        let plan = manager.plan_install("app").unwrap();

        assert!(manager.apply_install(plan));

        let store = manager.installed_store();

        assert_eq!(store.len(), 3);
        assert!(store.get_package("app").unwrap().is_direct());
        assert_eq!(
            store.get_package("ui").unwrap().installation_type(),
            InstallationType::Dependency
        );
        assert_eq!(
            store.get_package("core").unwrap().installation_type(),
            InstallationType::Dependency
        );
        assert_eq!(
            manager.command_history().iter().collect::<Vec<_>>(),
            vec!["install app"]
        );
    }

    #[test]
    fn reinstalling_direct_package_does_not_change_state_or_history() {
        let registry = create_registry(&[("app", &["core"]), ("core", &[])]);
        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "app");

        let plan = manager.plan_install("app").unwrap();

        assert_eq!(
            plan.packages_already_installed().collect::<Vec<_>>(),
            vec!["core", "app"]
        );
        assert!(!plan.has_changes());
        assert!(!manager.apply_install(plan));
        assert_eq!(manager.installed_store().len(), 2);
        assert_eq!(manager.command_history().len(), 1);
    }

    #[test]
    fn promotes_dependency_to_direct_when_requested_explicitly() {
        let registry = create_registry(&[("app", &["core"]), ("logger", &["app"]), ("core", &[])]);

        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "logger");

        let plan = manager.plan_install("app").unwrap();

        assert_eq!(
            plan.packages_already_installed().collect::<Vec<_>>(),
            vec!["core"]
        );
        assert_eq!(plan.packages_to_install().count(), 0);
        assert_eq!(plan.packages_to_promote().collect::<Vec<_>>(), vec!["app"]);

        assert!(manager.apply_install(plan));

        assert!(
            manager
                .installed_store()
                .get_package("app")
                .unwrap()
                .is_direct()
        );
        assert_eq!(
            manager
                .installed_store()
                .get_package("core")
                .unwrap()
                .installation_type(),
            InstallationType::Dependency
        );
        assert_eq!(
            manager.command_history().iter().collect::<Vec<_>>(),
            vec!["install app", "install logger"]
        );
    }

    #[test]
    fn planning_removal_does_not_change_store_or_history() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "app");

        let plan = manager.plan_removal("app").unwrap();

        let packages_to_remove = plan.packages_to_remove().collect::<Vec<_>>();

        assert_eq!(packages_to_remove.len(), 3);
        assert!(packages_to_remove.contains(&"app"));
        assert!(packages_to_remove.contains(&"ui"));
        assert!(packages_to_remove.contains(&"core"));
        assert_eq!(manager.installed_store().len(), 3);
        assert_eq!(manager.command_history().len(), 1);
    }

    #[test]
    fn applies_cascading_removal_and_records_one_command() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "app");

        let plan = manager.plan_removal("app").unwrap();

        assert!(manager.apply_removal(plan));

        assert!(manager.installed_store().is_empty());
        assert_eq!(
            manager.command_history().iter().collect::<Vec<_>>(),
            vec!["remove app", "install app"]
        );
    }

    #[test]
    fn removal_preserves_shared_dependency_used_by_another_direct_package() {
        let registry = create_registry(&[
            ("app", &["ui"]),
            ("ui", &["core"]),
            ("logger", &["core"]),
            ("core", &[]),
        ]);

        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "app");
        install_package(&mut manager, "logger");

        let plan = manager.plan_removal("app").unwrap();

        assert!(manager.apply_removal(plan));

        let store = manager.installed_store();

        assert!(!store.contains_package("app"));
        assert!(!store.contains_package("ui"));
        assert!(store.contains_package("logger"));
        assert!(store.contains_package("core"));
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn separates_new_packages_from_already_installed_packages() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let mut manager = PackageManager::new(registry);

        install_package(&mut manager, "core");

        let plan = manager.plan_install("app").unwrap();

        assert_eq!(
            plan.packages_to_install().collect::<Vec<_>>(),
            vec!["ui", "app"]
        );

        assert_eq!(plan.packages_to_promote().count(), 0);

        assert_eq!(
            plan.packages_already_installed().collect::<Vec<_>>(),
            vec!["core"]
        );

        assert!(plan.has_changes());
    }
}
