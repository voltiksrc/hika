use hika::conf::{self, Config};
use std::{fs, path::PathBuf};
use tempfile::tempdir;

#[test]
fn defaults() {
    let config = Config::default();

    assert!(config.color);
    assert!(!config.bitstream);
    assert_eq!(config.parallel_downloads, 1);
    assert_eq!(config.root_dir, PathBuf::from("./root"));
    assert_eq!(config.cache_dir, PathBuf::from("./cache"));
}

#[test]
fn valid_config() {
    let input = r#"
        Color false
        Bitstream true
        Parallel_Downloads 5
        RootDir ./test-root
        CacheDir ./test-cache
    "#;

    let config = conf::parse(input).unwrap();

    assert!(!config.color);
    assert!(config.bitstream);
    assert_eq!(config.parallel_downloads, 5);
    assert_eq!(config.root_dir, PathBuf::from("./test-root"));
    assert_eq!(config.cache_dir, PathBuf::from("./test-cache"));
}

#[test]
fn invalid_config() {
    let inputs = [
        "Color yes",
        "Bitstream 123",
        "Parallel_Downloads 0",
        "Parallel_Downloads -1",
        "Parallel_Downloads hello",
        "RootDir",
        "CacheDir",
        "UnknownDirective true",
    ];

    for input in inputs {
        assert!(
            conf::parse(input).is_err(),
            "Unexpectedly accepted: {input}"
        );
    }
}

#[test]
fn duplicate_directive() {
    let input = "Color true\nColor false";

    let err = conf::parse(input).unwrap_err();

    assert!(err.to_string().contains("Duplicate directive"));
}

#[test]
fn comments_and_defaults() {
    let input = r#"
        # Hika configuration

        Bitstream true

        # Everything else uses defaults.
    "#;

    let config = conf::parse(input).unwrap();

    assert!(config.bitstream);
    assert!(config.color);
    assert_eq!(config.parallel_downloads, 1);
}

#[test]
fn load_config() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("hika.conf");

    fs::write(&path, "Color false\nBitstream true").unwrap();

    let config = conf::load(&path).unwrap();

    assert!(!config.color);
    assert!(config.bitstream);
}

#[test]
fn missing_config() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("missing.conf");

    let config = conf::load(&path).unwrap();

    assert!(config.color);
    assert!(!config.bitstream);
    assert_eq!(config.parallel_downloads, 1);
}

#[test]
fn invalid_config_file() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("hika.conf");

    fs::write(&path, "Color invalid").unwrap();

    assert!(conf::load(&path).is_err());
}

#[test]
fn unreadable_config() {
    let dir = tempdir().unwrap();

    // A directory cannot be read as a configuration file.
    assert!(conf::load(dir.path()).is_err());
}
