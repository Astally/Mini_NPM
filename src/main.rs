use mini_npm::model::package_definition::PackageDefinition;

fn main() {
    let app = PackageDefinition {
        name: String::from("app"),
        dependencies: vec![String::from("ui"), String::from("net")],
    };

    println!("{app:#?}");
}
