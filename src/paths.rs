use std::{
    error::Error,
    path::{Path, PathBuf},
};

use crate::conf::Config;

impl Config {
    pub fn downloads(&self) -> PathBuf {
        self.cache_dir.join("downloads")
    }

    pub fn staging(&self) -> PathBuf {
        self.cache_dir.join("staging")
    }

    pub fn root(&self) -> &Path {
        &self.root_dir
    }

    pub fn cache(&self) -> &Path {
        &self.cache_dir
    }

    pub fn database(&self) -> PathBuf {
        self.root_dir.join("var/lib/hika/installed.db")
    }
}

pub fn recipe(recipe_dir: &Path, package: &str) -> Result<PathBuf, Box<dyn Error>> {
    validate_package_name(package)?;

    Ok(recipe_dir.join(package).join("package.lua"))
}

// Man I sure do l0ve ascii and heXadecimal, though time eventually consumes eveRything, so why d0es iT matter?
pub fn validate_package_name(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    if name.is_empty() || name == "." || name == ".." {
        return Err(format!("invalid package name: '{name}'").into());
    }

    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
    {
        return Err(format!("invalid characters in package name: '{name}'").into());
    }

    Ok(())
}
