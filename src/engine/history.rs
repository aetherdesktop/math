/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::MathResult;
use gtk4::glib;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: String,
    pub timestamp: i64,
}

#[derive(Debug)]
pub struct HistoryManager {
    path: PathBuf,
    entries: Vec<HistoryEntry>,
}

impl HistoryManager {
    pub fn new() -> Self {
        let mut path = glib::user_data_dir();
        path.push("org.aether.Math");
        std::fs::create_dir_all(&path).ok();
        path.push("history.json");

        let entries = if path.exists() {
            let file = std::fs::File::open(&path).ok();
            file.and_then(|f| serde_json::from_reader(f).ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        Self { path, entries }
    }

    pub fn add_entry(&mut self, expression: String, result: String) -> MathResult<()> {
        let entry = HistoryEntry {
            expression,
            result,
            timestamp: glib::DateTime::now_local()
                .map(|dt| dt.to_unix())
                .unwrap_or(0),
        };
        self.entries.push(entry);
        self.save()
    }

    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    pub fn clear(&mut self) -> MathResult<()> {
        self.entries.clear();
        self.save()
    }

    fn save(&self) -> MathResult<()> {
        let file = std::fs::File::create(&self.path)?;
        serde_json::to_writer_pretty(file, &self.entries)?;
        Ok(())
    }
}

impl Default for HistoryManager {
    fn default() -> Self {
        Self::new()
    }
}
