use std::{
    error::Error,
    path::{Path, PathBuf},
};

pub fn cache() -> PathBuf {
    PathBuf::from("cache")
}

pub fn downloads() -> PathBuf {
    cache().join("downloads")
}

pub fn staging() -> PathBuf {
    cache().join("staging")
}

pub fn root() -> PathBuf {
    PathBuf::from("root")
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
