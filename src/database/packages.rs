// SPDX-License-Identifier: GPL-3.0-only

use super::Database;
use rusqlite::{Result, params};

impl Database {
    /// Registers a package in the installed package database.
    pub fn register(&self, name: &str, version: &str) -> Result<()> {
        self.conn.execute(
            include_str!("sql/packages/insert.sql"),
            params![name, version],
        )?;

        Ok(())
    }

    /// Checks whether a package is currently installed.
    pub fn is_installed(&self, name: &str) -> Result<bool> {
        self.conn
            .query_row(include_str!("sql/packages/exists.sql"), [name], |row| {
                row.get(0)
            })
    }
}
