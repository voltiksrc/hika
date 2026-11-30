use hika::database::Database;
use tempfile::tempdir;

#[test]
fn register_package() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("installed.db");

    let db = Database::open(&path).unwrap();

    assert!(!db.is_installed("filesystem").unwrap());

    db.register("filesystem", "1.0.0").unwrap();

    assert!(db.is_installed("filesystem").unwrap());
}
