//! Runtime configuration for hika.
//!
//! Parses configuration directives and applies default values
//! to options that were not explicitly specified.

use std::{error::Error, path::PathBuf};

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
            root_dir: PathBuf::from("./root"),
            cache_dir: PathBuf::from("./cache"),
        }
    }
}

pub fn parse(input: &str) -> Result<Config, Box<dyn Error>> {
    let mut config = Config::default();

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

        match key {
            "Color" => config.color = value.parse()?,
            "Bitstream" => config.bitstream = value.parse(),
            "ParallelDownloads" => config.parallel_downloads = value.parse()?,
            _ => return Err(format!("Unknown directive '{key}' at line {}", index + 1).into()),
        }
    }

    Ok(config)
}


// Not everything is configured through a file.
