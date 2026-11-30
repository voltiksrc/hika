// SPDX-License-Identifier: GPL-3.0-only

use super::Database;
use rusqlite::{OptionalExtension, Result};

impl Database {
    /// Returns the package that owns the specified path.
    pub fn file_owner(&self, path: &str) -> Result<Option<String>> {
        self.conn
            .query_row(include_str!("sql/files/owner.sql"), [path], |row| {
                row.get(0)
            })
            .optional()
    }

    /// Returns all registered files belonging to a package.
    pub fn package_files(&self, name: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(include_str!("sql/files/list.sql"))?;

        let rows = stmt.query_map([name], |row| row.get(0))?;

        rows.collect()
    }
}
