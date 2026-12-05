# Mini NPM

A small in-memory package manager built with Rust as a Data Structures course project.

Mini NPM simulates the basic behavior of a package manager through an interactive command-line interface. It manages package dependencies, calculates installation order, detects circular dependencies, and performs safe cascading removals.

The project focuses on implementing and using fundamental data structures and graph algorithms rather than downloading or installing real software.

## Features

- Interactive command-line interface.
- Load package definitions and dependencies from a JSON registry.
- Install packages together with their direct and indirect dependencies.
- Detect missing packages and circular dependencies.
- Calculate a valid installation order using graph algorithms.
- Prevent duplicate installations.
- Promote an installed dependency to a direct package when explicitly requested.
- Perform safe and cascading package removal.
- Preserve shared dependencies that are still required by other installed packages.
- Preview installation and removal plans before applying changes.
- Confirm or cancel operations using `y/n`.
- Display installed packages and their installation types.
- Keep a history of successful state-changing commands.

## Requirements

- Rust toolchain with Rust 2024 Edition support.
- Cargo.

The project uses `serde_json` for reading the initial package registry. The core package management logic and required data structures are implemented within the project.

## Getting Started

Clone the repository:

```bash
git clone https://github.com/Astally/Mini_NPM.git
cd Mini_NPM
```

Run the application:

```bash
cargo run
```

The application loads the default registry from:

```text
data/registry.json
```

After loading the registry, the interactive terminal is started:

```text
mini-npm>
```

## Available Commands

| Command | Description |
|---|---|
| `install <package>` | Install a package and its dependencies. |
| `remove <package>` | Safely remove a directly installed package and its unused dependencies. |
| `list` | Display all installed packages and their installation types. |
| `history` | Display successful state-changing commands, newest first. |
| `help` | Show available commands and their syntax. |
| `exit` | Exit the application. |
| `quit` | Exit the application. |

### Example Usage

Install a package:

```text
mini-npm> install app
```

The application calculates the required installation plan and displays the packages that are already installed and the packages that need to be installed.

The user must confirm the operation:

```text
Proceed with installation? [y/n]:
```

Enter `y` to apply the installation or `n` to cancel it.

Display installed packages:

```text
mini-npm> list

Installed packages:
  app (Direct), ui (Dependency), core (Dependency)
```

Remove a package:

```text
mini-npm> remove app
```

A removal plan is displayed before confirmation. If the operation is valid and confirmed, the requested package and its unused dependencies are removed.

Display command history:

```text
mini-npm> history

Command history:
  1. remove app
  2. install app
```

## Package Registry

Package definitions are stored separately from the core application logic in `data/registry.json`.

The registry uses a JSON object where each key represents a package name and its value is an array containing its direct dependencies.

Example:

```json
{
    "app": ["ui", "net"],
    "ui": ["core", "utils"],
    "net": ["core"],
    "core": ["z"],
    "utils": [],
    "z": [],
    "logger": ["utils"]
}
```

For example:

- `app` depends on `ui` and `net`.
- `ui` depends on `core` and `utils`.
- `net` also depends on `core`.
- `core` depends on `z`.
- `utils` and `z` have no dependencies.
- `logger` depends on `utils`.

The registry can be modified without changing the package management logic.

## Architecture

The project follows the Model-View-Controller (MVC) architecture, with an additional infrastructure module for loading the initial registry.

### Model

The Model layer stores package definitions and the current application state.

- **PackageDefinition:** Represents a package and its direct dependencies.
- **PackageRegistry:** Stores and provides access to package definitions.
- **InstalledPackage:** Represents an installed package and its installation type (`Direct` or `Dependency`).
- **InstalledStore:** Maintains the collection of installed packages and prevents duplicate installations.
- **CommandHistory:** Stores successful state-changing commands from newest to oldest.

### Controller

The Controller layer contains the package management logic.

- **DependencyResolver:** Analyzes the dependency graph, detects cycles and missing packages, calculates installation order, and creates removal plans.
- **PackageManager:** Coordinates installation and removal operations, manages the installed package state, and updates command history.

The package manager separates planning from applying changes. This allows the application to show a preview and wait for user confirmation before modifying the installed package state.

### View

- **CommandInterface:** Handles user input, parses commands, displays previews and results, and requests installation or removal confirmation.

The View layer does not implement dependency graph algorithms or directly modify the installed package store.

### Infrastructure

- **RegistryLoader:** Reads the JSON registry file, validates its structure, and converts it into a `PackageRegistry`.

## Custom Data Structures

The three required data structures are implemented manually and used in the main application logic.

### Linked List

A generic singly linked list is implemented using `Node<T>`, `Option`, and `Box`.

Main operations include:

- `push_front`
- `pop_front`
- `front`
- `iter`

Typical time complexities:

| Operation | Complexity |
|---|---|
| Insert at front | O(1) |
| Remove from front | O(1) |
| Access front element | O(1) |
| Traverse the list | O(n) |

**Usage in the project:**

- Storing command history.
- Maintaining discovered and completed packages.
- Representing installation and removal plans.

### Stack

A generic Stack is implemented on top of the custom Linked List.

It follows the LIFO (Last In, First Out) principle.

Main operations include:

- `push`
- `pop`
- `peek`

The main operations take O(1) time.

**Usage in the project:**

The Stack is used in the iterative Depth-First Search (DFS) algorithm to track the active dependency traversal path and detect circular dependencies.

### Queue

A generic Queue is implemented using two custom Stacks.

It follows the FIFO (First In, First Out) principle.

Main operations include:

- `enqueue`
- `dequeue`
- `front`

`enqueue` takes O(1) time, while `dequeue` takes amortized O(1) time because each element is transferred between the two stacks at most once.

**Usage in the project:**

The Queue is used for Breadth-First Search (BFS), dependency discovery, and processing packages during topological sorting.

## Dependency Resolution

Dependency resolution is one of the main parts of Mini NPM.

### Installation

When a package is requested for installation, the application:

1. Checks whether the requested package exists in the registry.
2. Uses iterative DFS to validate its dependency graph.
3. Detects circular dependencies and missing packages.
4. Uses BFS to discover direct and indirect dependencies.
5. Uses Kahn's topological sorting algorithm to calculate a valid installation order.
6. Compares the result with the current installed package state.
7. Creates an installation plan.

Dependencies are placed before the packages that require them.

### Safe Removal

When a directly installed package is requested for removal, the application:

1. Checks whether the package is installed as a direct package.
2. Checks whether another installed package still requires it.
3. Finds the dependency closure of the requested package.
4. Finds the dependencies still required by the remaining direct packages.
5. Creates a removal plan containing packages to remove and packages to keep.

Shared dependencies are preserved as long as another installed direct package still requires them.

## Important Behavior Rules

The application is designed to handle the following cases:

- **Transitive dependencies:** All required dependency levels are considered.
- **Reinstallation:** Installing an already direct package does not change its state.
- **Promotion:** An installed dependency becomes direct when explicitly requested.
- **Safe removal:** Dependency-only packages cannot be removed directly.
- **Cascading removal:** Unused dependencies are removed together with the requested package.
- **Shared dependencies:** A package required by another installed package is preserved.
- **Circular dependencies:** Invalid dependency cycles are detected and rejected.
- **Duplicate dependencies:** A package is processed only once.
- **Atomic operations:** Failed or cancelled installation and removal requests do not modify the installed package state.

## Running Tests

Run the complete test suite:

```bash
cargo test
```

Check code formatting:

```bash
cargo fmt --check
```

Run Clippy with warnings treated as errors:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

## Project Structure

```text
Mini_NPM/
├── data/
│   └── registry.json
├── src/
│   ├── controller/
│   │   ├── dependency_resolver.rs
│   │   ├── package_manager.rs
│   │   └── mod.rs
│   ├── data_structures/
│   │   ├── linked_list.rs
│   │   ├── stack.rs
│   │   ├── queue.rs
│   │   └── mod.rs
│   ├── infrastructure/
│   │   ├── registry_loader.rs
│   │   └── mod.rs
│   ├── model/
│   │   ├── package_definition.rs
│   │   ├── package_registry.rs
│   │   ├── installed_package.rs
│   │   ├── installed_store.rs
│   │   ├── command_history.rs
│   │   └── mod.rs
│   ├── view/
│   │   ├── command_interface.rs
│   │   └── mod.rs
│   ├── lib.rs
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

## Scope and Limitations

Mini NPM is an in-memory package manager simulation developed for educational purposes.

- It does not download packages from the internet.
- It does not install or remove actual software from the operating system.
- Package version resolution is not implemented.
- Installed package state and command history are maintained in memory and are reset when the application restarts.
- Manifest-based batch installation (`install-json` and `install-file`) is not included in the current implementation.

The main goal is to demonstrate custom data structure implementation, graph traversal, dependency resolution, safe state management, and MVC separation in Rust.