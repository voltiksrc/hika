use std::{collections::HashSet, error::Error, path::Path};

use crate::{paths, recipe};

fn dfs(
    node: &str,
    recipe_dir: &Path,
    resolved: &mut HashSet<String>,
    visiting: &mut HashSet<String>,
    path: &mut Vec<String>,
    order: &mut Vec<String>,
) -> Result<(), Box<dyn Error>> {
    if visiting.contains(node) {
        let start = path.iter().position(|n| n == node).unwrap();

        let mut cycle = path[start..].to_vec();
        cycle.push(node.to_string());

        return Err(format!("Circular dependency chain: {}", cycle.join(" -> ")).into());
    }

    // Skip already resolved files
    if resolved.contains(node) {
        return Ok(());
    }

    visiting.insert(node.to_string());
    path.push(node.to_string());

    let recipe_path = paths::recipe(recipe_dir, node)?;
    let package = recipe::load_recipe(&recipe_path)
        .map_err(|err| format!("Failed to load recipe for '{node}': {err}"))?;

    let deps = package.runtime_deps;

    // Iterate through dependencies and recursively order them
    for dep in deps {
        dfs(&dep, recipe_dir, resolved, visiting, path, order)?;
    }

    visiting.remove(node);
    path.pop();

    resolved.insert(node.to_string());
    order.push(node.to_string());

    Ok(())
}

pub fn resolve(packages: &[String], recipe_dir: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut resolved = HashSet::new();
    let mut visiting = HashSet::new();
    let mut path = Vec::new();
    let mut order = Vec::new();

    // Even dependency graphs are noT 1mmuNe to decayinG
    for pkg in packages {
        dfs(
            pkg,
            recipe_dir,
            &mut resolved,
            &mut visiting,
            &mut path,
            &mut order,
        )?;
    }

    Ok(order)
}
