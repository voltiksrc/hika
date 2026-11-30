use rusqlite::{Connection, Result};
use std::path::Path;

mod files;
mod packages;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;

        conn.pragma_update(None, "foreign_keys", true)?;
        conn.execute_batch(include_str!("sql/schema.sql"))?;

        Ok(Self { conn })
    }
}
