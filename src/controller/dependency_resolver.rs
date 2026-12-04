use crate::data_structures::linked_list::LinkedList;
use crate::data_structures::queue::Queue;
use crate::data_structures::stack::Stack;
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
}
