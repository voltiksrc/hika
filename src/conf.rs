//! Runtime configuration for hika.
//!
//! Parses configuration directives and applies default values
//! to options that were not explicitly specified.

use std::{
    collections::HashSet,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

pub const CONF_FILE: &str = "/etc/hika.conf";

#[derive(Debug, Clone)]
pub struct Config {
    pub color: bool,
    pub bitstream: bool,
    pub parallel_downloads: usize,
    pub root_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            color: true,
            bitstream: false,
            parallel_downloads: 1,
            root_dir: PathBuf::from("./root"),
            cache_dir: PathBuf::from("./cache"),
        }
    }
}

pub fn parse(input: &str) -> Result<Config, Box<dyn Error>> {
    let mut config = Config::default();

    // Keep track of already used settings so we prevent duplicates
    let mut seen = HashSet::new();

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();

        // Ignore blank lines and comments.
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (key, value) = line
            .split_once(char::is_whitespace)
            .ok_or_else(|| format!("Missing value at line {}", index + 1))?;

        let value = value.trim();

        // Reject duplicate configuration directives.
        if !seen.insert(key) {
            return Err(format!("Duplicate directive '{key}' at line {}", index + 1).into());
        }

        match key {
            "Color" => {
                config.color = value
                    .parse()
                    .map_err(|_| format!("Invalid boolean for '{key}' at line {}", index + 1))?
            }
            "Bitstream" => config.bitstream = value.parse()?,
            "Parallel_Downloads" => config.parallel_downloads = value.parse()?,
            "RootDir" => config.root_dir = PathBuf::from(value),
            "CacheDir" => config.cache_dir = PathBuf::from(value),
            _ => return Err(format!("Unknown directive '{key}' at line {}", index + 1).into()),
        }
    }

    validate(&config)?;

    Ok(config)
}

fn validate(config: &Config) -> Result<(), Box<dyn Error>> {
    if config.parallel_downloads == 0 {
        return Err("Parallel_Downloads must be greater than zero".into());
    }

    if config.root_dir.as_os_str().is_empty() {
        return Err("RootDir must not be empty".into());
    }

    if config.cache_dir.as_os_str().is_empty() {
        return Err("CacheDir must not be empty".into());
    }

    Ok(())
}

pub fn load(path: &Path) -> Result<Config, Box<dyn Error>> {
    match fs::read_to_string(path) {
        Ok(content) => parse(&content),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(err) => Err(err.into()),
    }
}

// Not everything is configured through a file.
