// SPDX-License-Identifier: GPL-3.0-only

use std::{error::Error, fs, path::Path};
use tempfile::Builder;

use crate::{archive, conf::Config, conflict, downloader, merge, output, paths, recipe};

pub fn acquire_package(name: &str, config: &Config) -> Result<(), Box<dyn Error>> {
    let path = paths::recipe(Path::new("recipe"), name)?;

    output::begin(&format!("Loading recipe for {name}"));

    let result = recipe::load_recipe(&path);

    output::end(result.is_ok());

    let package = result?;

    output::info(&format!(
        "Loaded recipe for {} {}",
        package.name, package.version
    ));

    let artifact = package
        .artifacts
        .first()
        .ok_or("Package has no artifacts")?;

    let url = artifact
        .urls
        .first()
        .ok_or("Artifact has no download URLs")?;

    output::info(&format!("Selected download URL: {url}"));

    let parsed = url::Url::parse(url)?;

    // Get the filename from the url rather than hardcoding it
    let filename = parsed
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .filter(|name| !name.is_empty())
        .ok_or("URL has no filename")?;

    let destination = config.downloads().join(filename);

    fs::create_dir_all(config.downloads())?;

    downloader::download(artifact, &destination)?;

    let staging_dir = config.staging();
    fs::create_dir_all(&staging_dir)?;

    // Create a unique staging dir to account for stale staging directories and files
    let staging = Builder::new().prefix("hika-").tempdir_in(&staging_dir)?;

    output::begin(&format!("Extracting {}-{}", package.name, package.version));

    let result = archive::extract(&destination, staging.path());

    output::end(result.is_ok());

    result?;

    let root = config.root();

    fs::create_dir_all(root)?;

    output::begin("Checking conflicts");
    let conflicts = conflict::check_conflicts(staging.path(), root);
    output::end(conflicts.is_ok());
    conflicts?;

    output::begin("Merging files into root");
    let deployment = merge::merge(staging.path(), root);
    output::end(deployment.is_ok());
    let _deployment = deployment?;

    output::success(&format!(
        "Installed {}-{} successfully!",
        package.name, package.version
    ));

    // TODO: Register package in SQLite.

    Ok(())
}
