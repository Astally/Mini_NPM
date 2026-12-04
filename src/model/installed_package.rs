#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallationType {
    Direct,
    Dependency,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPackage {
    name: String,
    installation_type: InstallationType,
}

impl InstalledPackage {
    pub(super) fn new(name: String, installation_type: InstallationType) -> Self {
        Self {
            name,
            installation_type,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn installation_type(&self) -> InstallationType {
        self.installation_type
    }

    pub fn is_direct(&self) -> bool {
        self.installation_type == InstallationType::Direct
    }

    pub(super) fn mark_as_direct(&mut self) {
        self.installation_type = InstallationType::Direct;
    }
}
