use crate::data_structures::linked_list::LinkedList;
use crate::data_structures::queue::Queue;
use crate::data_structures::stack::Stack;
use crate::model::installed_store::InstalledStore;
use crate::model::package_registry::PackageRegistry;
use std::error::Error;
use std::fmt;

#[derive(Debug, Default)]
pub struct DependencyResolver;

#[derive(Debug, PartialEq, Eq)]
pub enum ResolutionError {
    PackageNotFound(String),
    CircularDependency(String),
}

#[derive(Debug)]
struct DfsFrame {
    package_name: String,
    next_dependency_index: usize,
}

#[derive(Debug)]
struct PackageProgress {
    package_name: String,
    remaining_dependencies: usize,
}

impl fmt::Display for ResolutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PackageNotFound(package_name) => {
                write!(
                    formatter,
                    "Package '{package_name}' does not exist in the registry"
                )
            }
            Self::CircularDependency(path) => {
                write!(formatter, "Circular dependency detected: {path}")
            }
        }
    }
}

impl Error for ResolutionError {}

#[derive(Debug)]
pub struct RemovalPlan {
    requested_package: String,
    packages_to_remove: LinkedList<String>,
    packages_to_keep: LinkedList<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RemovalError {
    PackageNotInstalled(String),
    CannotRemoveDependency(String),
    RequiredByInstalledPackage {
        package_name: String,
        dependent_package: String,
    },
    PackageNotFound(String),
    DependencyNotInstalled {
        package_name: String,
        dependency_name: String,
    },
}

impl RemovalPlan {
    pub fn packages_to_remove(&self) -> impl Iterator<Item = &str> {
        self.packages_to_remove.iter().map(String::as_str)
    }

    pub fn packages_to_keep(&self) -> impl Iterator<Item = &str> {
        self.packages_to_keep.iter().map(String::as_str)
    }

    pub fn requested_package(&self) -> &str {
        &self.requested_package
    }
}

impl fmt::Display for RemovalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PackageNotInstalled(package_name) => {
                write!(formatter, "Package '{package_name}' is not installed")
            }
            Self::CannotRemoveDependency(package_name) => {
                write!(
                    formatter,
                    "Package '{package_name}' is installed only as a dependency"
                )
            }
            Self::RequiredByInstalledPackage {
                package_name,
                dependent_package,
            } => {
                write!(
                    formatter,
                    "Package '{package_name}' is required by installed package '{dependent_package}'"
                )
            }
            Self::PackageNotFound(package_name) => {
                write!(
                    formatter,
                    "Package '{package_name}' does not exist in the registry"
                )
            }
            Self::DependencyNotInstalled {
                package_name,
                dependency_name,
            } => {
                write!(
                    formatter,
                    "Package '{package_name}' depends on '{dependency_name}', but it is not installed"
                )
            }
        }
    }
}

impl Error for RemovalError {}

impl DependencyResolver {
    pub fn new() -> Self {
        Self
    }

    pub fn resolve_install_order(
        &self,
        registry: &PackageRegistry,
        package_name: &str,
    ) -> Result<LinkedList<String>, ResolutionError> {
        if !registry.contains_package(package_name) {
            return Err(ResolutionError::PackageNotFound(package_name.to_owned()));
        }

        self.validate_dependencies(registry, package_name)?;

        self.build_install_order(registry, package_name)
    }

    pub fn plan_removal(
        &self,
        registry: &PackageRegistry,
        installed_store: &InstalledStore,
        package_name: &str,
    ) -> Result<RemovalPlan, RemovalError> {
        let installed_package = installed_store
            .get_package(package_name)
            .ok_or_else(|| RemovalError::PackageNotInstalled(package_name.to_owned()))?;

        if !installed_package.is_direct() {
            return Err(RemovalError::CannotRemoveDependency(
                package_name.to_owned(),
            ));
        }

        for installed_package in installed_store.packages() {
            if installed_package.name() == package_name {
                continue;
            }

            let definition = registry
                .get_package(installed_package.name())
                .ok_or_else(|| {
                    RemovalError::PackageNotFound(installed_package.name().to_owned())
                })?;

            if definition
                .dependencies
                .iter()
                .any(|dependency_name| dependency_name == package_name)
            {
                return Err(RemovalError::RequiredByInstalledPackage {
                    package_name: package_name.to_owned(),
                    dependent_package: installed_package.name().to_owned(),
                });
            }
        }

        let target_closure = Self::collect_dependency_closure(
            registry,
            installed_store,
            std::iter::once(package_name.to_owned()),
        )?;

        let remaining_direct_roots = installed_store
            .packages()
            .iter()
            .filter(|package| package.is_direct() && package.name() != package_name)
            .map(|package| package.name().to_owned());

        let retained_closure =
            Self::collect_dependency_closure(registry, installed_store, remaining_direct_roots)?;

        let mut packages_to_remove = LinkedList::new();
        let mut packages_to_keep = LinkedList::new();

        for installed_package in installed_store.packages() {
            let package_name = installed_package.name();

            let belongs_to_target = target_closure.iter().any(|name| name == package_name);

            let is_still_required = retained_closure.iter().any(|name| name == package_name);

            if belongs_to_target && !is_still_required {
                packages_to_remove.push_front(package_name.to_owned());
            } else {
                packages_to_keep.push_front(package_name.to_owned());
            }
        }

        Ok(RemovalPlan {
            requested_package: package_name.to_owned(),
            packages_to_remove,
            packages_to_keep,
        })
    }

    fn collect_dependency_closure(
        registry: &PackageRegistry,
        installed_store: &InstalledStore,
        roots: impl Iterator<Item = String>,
    ) -> Result<LinkedList<String>, RemovalError> {
        let mut discovered = LinkedList::new();
        let mut pending = Queue::new();

        for root in roots {
            if !registry.contains_package(&root) {
                return Err(RemovalError::PackageNotFound(root));
            }

            if !installed_store.contains_package(&root) {
                return Err(RemovalError::PackageNotInstalled(root));
            }

            let already_discovered = discovered
                .iter()
                .any(|discovered_name| discovered_name == &root);

            if !already_discovered {
                discovered.push_front(root.clone());
                pending.enqueue(root);
            }
        }

        while let Some(current_name) = pending.dequeue() {
            let package = registry
                .get_package(&current_name)
                .ok_or_else(|| RemovalError::PackageNotFound(current_name.clone()))?;

            for dependency_name in &package.dependencies {
                if !registry.contains_package(dependency_name) {
                    return Err(RemovalError::PackageNotFound(dependency_name.clone()));
                }

                if !installed_store.contains_package(dependency_name) {
                    return Err(RemovalError::DependencyNotInstalled {
                        package_name: current_name.clone(),
                        dependency_name: dependency_name.clone(),
                    });
                }

                let already_discovered = discovered
                    .iter()
                    .any(|discovered_name| discovered_name == dependency_name);

                if !already_discovered {
                    discovered.push_front(dependency_name.clone());
                    pending.enqueue(dependency_name.clone());
                }
            }
        }

        Ok(discovered)
    }

    fn validate_dependencies(
        &self,
        registry: &PackageRegistry,
        package_name: &str,
    ) -> Result<(), ResolutionError> {
        let mut frames = Stack::new();
        let mut completed = LinkedList::new();

        frames.push(DfsFrame {
            package_name: package_name.to_owned(),
            next_dependency_index: 0,
        });

        while let Some(mut frame) = frames.pop() {
            let package = registry
                .get_package(&frame.package_name)
                .ok_or_else(|| ResolutionError::PackageNotFound(frame.package_name.clone()))?;

            if frame.next_dependency_index >= package.dependencies.len() {
                completed.push_front(frame.package_name);
                continue;
            }

            let dependency_name = package.dependencies[frame.next_dependency_index].clone();

            frame.next_dependency_index += 1;
            frames.push(frame);

            if completed
                .iter()
                .any(|completed_name| completed_name == &dependency_name)
            {
                continue;
            }

            if frames
                .iter()
                .any(|active_frame| active_frame.package_name == dependency_name)
            {
                let cycle_path = Self::build_cycle_path(&frames, &dependency_name);

                return Err(ResolutionError::CircularDependency(cycle_path));
            }

            if !registry.contains_package(&dependency_name) {
                return Err(ResolutionError::PackageNotFound(dependency_name));
            }

            frames.push(DfsFrame {
                package_name: dependency_name,
                next_dependency_index: 0,
            });
        }

        Ok(())
    }

    fn build_cycle_path(frames: &Stack<DfsFrame>, target: &str) -> String {
        let mut cycle_path = String::new();

        for frame in frames.iter() {
            if cycle_path.is_empty() {
                cycle_path.push_str(&frame.package_name);
            } else {
                cycle_path = format!("{} -> {}", frame.package_name, cycle_path);
            }

            if frame.package_name == target {
                break;
            }
        }

        format!("{cycle_path} -> {target}")
    }

    fn build_install_order(
        &self,
        registry: &PackageRegistry,
        package_name: &str,
    ) -> Result<LinkedList<String>, ResolutionError> {
        let mut discovered = LinkedList::new();
        let mut discovery_queue = Queue::new();

        discovered.push_front(package_name.to_owned());
        discovery_queue.enqueue(package_name.to_owned());

        while let Some(current_name) = discovery_queue.dequeue() {
            let package = registry
                .get_package(&current_name)
                .ok_or_else(|| ResolutionError::PackageNotFound(current_name.clone()))?;

            for dependency_name in &package.dependencies {
                let already_discovered = discovered
                    .iter()
                    .any(|discovered_name| discovered_name == dependency_name);

                if !already_discovered {
                    if !registry.contains_package(dependency_name) {
                        return Err(ResolutionError::PackageNotFound(dependency_name.clone()));
                    }

                    discovered.push_front(dependency_name.clone());
                    discovery_queue.enqueue(dependency_name.clone());
                }
            }
        }

        let mut package_progress = Vec::new();

        for discovered_name in discovered.iter() {
            let package = registry
                .get_package(discovered_name)
                .ok_or_else(|| ResolutionError::PackageNotFound(discovered_name.clone()))?;

            let mut remaining_dependencies = 0;

            for (index, dependency_name) in package.dependencies.iter().enumerate() {
                if !package.dependencies[..index].contains(dependency_name) {
                    remaining_dependencies += 1;
                }
            }

            package_progress.push(PackageProgress {
                package_name: discovered_name.clone(),
                remaining_dependencies,
            });
        }

        let mut ready_packages = Queue::new();

        for progress in &package_progress {
            if progress.remaining_dependencies == 0 {
                ready_packages.enqueue(progress.package_name.clone());
            }
        }

        let mut ordered_names = Vec::new();

        while let Some(ready_name) = ready_packages.dequeue() {
            ordered_names.push(ready_name.clone());

            for progress in &mut package_progress {
                if progress.remaining_dependencies == 0 {
                    continue;
                }

                let package = registry
                    .get_package(&progress.package_name)
                    .ok_or_else(|| {
                        ResolutionError::PackageNotFound(progress.package_name.clone())
                    })?;

                let depends_on_ready = package
                    .dependencies
                    .iter()
                    .any(|dependency_name| dependency_name == &ready_name);

                if depends_on_ready {
                    progress.remaining_dependencies -= 1;

                    if progress.remaining_dependencies == 0 {
                        ready_packages.enqueue(progress.package_name.clone());
                    }
                }
            }
        }

        debug_assert_eq!(ordered_names.len(), discovered.len());

        let mut install_order = LinkedList::new();

        for discovered_name in ordered_names.into_iter().rev() {
            install_order.push_front(discovered_name);
        }

        Ok(install_order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::installed_package::InstallationType;
    use crate::model::installed_store::InstalledStore;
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

    fn create_installed_store(entries: &[(&str, InstallationType)]) -> InstalledStore {
        let mut store = InstalledStore::new();

        for (name, installation_type) in entries {
            store.install_package(name, *installation_type);
        }

        store
    }

    #[test]
    fn resolves_dependencies_before_requested_package() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app").unwrap();

        let package_names = result.iter().map(String::as_str).collect::<Vec<_>>();

        assert_eq!(package_names, vec!["core", "ui", "app"]);
    }

    #[test]
    fn handles_shared_dependencies_without_false_cycle() {
        let registry = create_registry(&[
            ("app", &["ui", "net"]),
            ("ui", &["core"]),
            ("net", &["core"]),
            ("core", &[]),
        ]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app").unwrap();

        let package_names = result.iter().map(String::as_str).collect::<Vec<_>>();

        assert_eq!(package_names, vec!["core", "net", "ui", "app"]);
    }

    #[test]
    fn ignores_duplicate_dependencies() {
        let registry = create_registry(&[("app", &["ui", "ui"]), ("ui", &[])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app").unwrap();

        let package_names = result.iter().map(String::as_str).collect::<Vec<_>>();

        assert_eq!(package_names, vec!["ui", "app"]);
    }

    #[test]
    fn reports_missing_dependency() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["ghost"])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app");

        assert_eq!(
            result.unwrap_err(),
            ResolutionError::PackageNotFound("ghost".to_owned())
        );
    }

    #[test]
    fn reports_circular_dependency_with_path() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &["app"])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app");

        assert_eq!(
            result.unwrap_err(),
            ResolutionError::CircularDependency("app -> ui -> core -> app".to_owned())
        );
    }

    #[test]
    fn reports_self_referencing_dependency() {
        let registry = create_registry(&[("app", &["app"])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app");

        assert_eq!(
            result.unwrap_err(),
            ResolutionError::CircularDependency("app -> app".to_owned())
        );
    }

    #[test]
    fn reports_unknown_requested_package() {
        let registry = PackageRegistry::new();
        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "unknown");

        assert_eq!(
            result.unwrap_err(),
            ResolutionError::PackageNotFound("unknown".to_owned())
        );
    }

    #[test]
    fn places_transitive_dependency_before_direct_dependency() {
        let registry =
            create_registry(&[("app", &["core", "ui"]), ("ui", &["core"]), ("core", &[])]);

        let resolver = DependencyResolver::new();

        let result = resolver.resolve_install_order(&registry, "app").unwrap();

        let package_names = result.iter().map(String::as_str).collect::<Vec<_>>();

        assert_eq!(package_names, vec!["core", "ui", "app"]);
    }

    #[test]
    fn plans_cascading_removal_of_unused_dependencies() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &["core"]), ("core", &[])]);

        let installed_store = create_installed_store(&[
            ("app", InstallationType::Direct),
            ("ui", InstallationType::Dependency),
            ("core", InstallationType::Dependency),
        ]);

        let resolver = DependencyResolver::new();

        let plan = resolver
            .plan_removal(&registry, &installed_store, "app")
            .unwrap();

        let packages_to_remove = plan.packages_to_remove().collect::<Vec<_>>();

        assert_eq!(packages_to_remove.len(), 3);
        assert!(packages_to_remove.contains(&"app"));
        assert!(packages_to_remove.contains(&"ui"));
        assert!(packages_to_remove.contains(&"core"));
        assert_eq!(plan.packages_to_keep().count(), 0);
    }

    #[test]
    fn keeps_shared_dependency_required_by_another_direct_package() {
        let registry = create_registry(&[
            ("app", &["ui"]),
            ("ui", &["core"]),
            ("logger", &["core"]),
            ("core", &[]),
        ]);

        let installed_store = create_installed_store(&[
            ("app", InstallationType::Direct),
            ("ui", InstallationType::Dependency),
            ("core", InstallationType::Dependency),
            ("logger", InstallationType::Direct),
        ]);

        let resolver = DependencyResolver::new();

        let plan = resolver
            .plan_removal(&registry, &installed_store, "app")
            .unwrap();

        let packages_to_remove = plan.packages_to_remove().collect::<Vec<_>>();
        let packages_to_keep = plan.packages_to_keep().collect::<Vec<_>>();

        assert_eq!(packages_to_remove.len(), 2);
        assert!(packages_to_remove.contains(&"app"));
        assert!(packages_to_remove.contains(&"ui"));

        assert_eq!(packages_to_keep.len(), 2);
        assert!(packages_to_keep.contains(&"logger"));
        assert!(packages_to_keep.contains(&"core"));
    }

    #[test]
    fn keeps_direct_package_even_when_it_is_a_dependency() {
        let registry =
            create_registry(&[("app", &["plugin"]), ("plugin", &["core"]), ("core", &[])]);

        let installed_store = create_installed_store(&[
            ("app", InstallationType::Direct),
            ("plugin", InstallationType::Direct),
            ("core", InstallationType::Dependency),
        ]);

        let resolver = DependencyResolver::new();

        let plan = resolver
            .plan_removal(&registry, &installed_store, "app")
            .unwrap();

        let packages_to_remove = plan.packages_to_remove().collect::<Vec<_>>();
        let packages_to_keep = plan.packages_to_keep().collect::<Vec<_>>();

        assert_eq!(packages_to_remove, vec!["app"]);
        assert!(packages_to_keep.contains(&"plugin"));
        assert!(packages_to_keep.contains(&"core"));
    }

    #[test]
    fn rejects_removal_of_dependency_only_package() {
        let registry = create_registry(&[("ui", &[])]);
        let installed_store = create_installed_store(&[("ui", InstallationType::Dependency)]);

        let resolver = DependencyResolver::new();

        let result = resolver.plan_removal(&registry, &installed_store, "ui");

        assert_eq!(
            result.unwrap_err(),
            RemovalError::CannotRemoveDependency("ui".to_owned())
        );
    }

    #[test]
    fn rejects_removal_of_package_required_by_another_installed_package() {
        let registry = create_registry(&[("app", &[]), ("logger", &["app"])]);

        let installed_store = create_installed_store(&[
            ("app", InstallationType::Direct),
            ("logger", InstallationType::Direct),
        ]);

        let resolver = DependencyResolver::new();

        let result = resolver.plan_removal(&registry, &installed_store, "app");

        assert_eq!(
            result.unwrap_err(),
            RemovalError::RequiredByInstalledPackage {
                package_name: "app".to_owned(),
                dependent_package: "logger".to_owned(),
            }
        );
    }

    #[test]
    fn rejects_removal_of_uninstalled_package() {
        let registry = create_registry(&[("app", &[])]);
        let installed_store = InstalledStore::new();

        let resolver = DependencyResolver::new();

        let result = resolver.plan_removal(&registry, &installed_store, "app");

        assert_eq!(
            result.unwrap_err(),
            RemovalError::PackageNotInstalled("app".to_owned())
        );
    }

    #[test]
    fn reports_dependency_that_is_not_installed() {
        let registry = create_registry(&[("app", &["ui"]), ("ui", &[])]);

        let installed_store = create_installed_store(&[("app", InstallationType::Direct)]);

        let resolver = DependencyResolver::new();

        let result = resolver.plan_removal(&registry, &installed_store, "app");

        assert_eq!(
            result.unwrap_err(),
            RemovalError::DependencyNotInstalled {
                package_name: "app".to_owned(),
                dependency_name: "ui".to_owned(),
            }
        );
    }
}
