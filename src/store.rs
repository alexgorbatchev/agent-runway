//! Usage history in SQLite. The service and the CLI share one file.

use crate::forecast::Sample;
use agent_auth_cli::protocol::{ErrorDetail, ProviderUsageReport, parse_rfc3339};
use anyhow::{Context, Result};
use rusqlite::{Connection, OptionalExtension, params};
use std::{fs, os::unix::fs::PermissionsExt, path::Path, time::Duration};

const RETENTION_SECS: i64 = 90 * 24 * 3_600;
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS providers (
    provider TEXT PRIMARY KEY,
    attempted_at INTEGER NOT NULL,
    checked_at INTEGER,
    report TEXT,
    error TEXT
) STRICT;
CREATE TABLE IF NOT EXISTS samples (
    provider TEXT NOT NULL,
    limit_id TEXT NOT NULL,
    at INTEGER NOT NULL,
    used REAL NOT NULL,
    reset_at INTEGER,
    PRIMARY KEY (provider, limit_id, at)
) STRICT, WITHOUT ROWID;
";

pub struct Store {
    db: Connection,
}

/// The last successful report for a provider, and the error if a later check failed.
#[derive(Debug, Default)]
pub struct Latest {
    pub attempted_at: Option<i64>,
    pub checked_at: Option<i64>,
    pub report: Option<ProviderUsageReport>,
    pub error: Option<ErrorDetail>,
}

impl Store {
    /// Open the history in `dir`, creating both. Only the current user can read it.
    pub fn open(dir: &Path) -> Result<Self> {
        let context = || format!("could not open the usage history in {}", dir.display());
        fs::create_dir_all(dir).with_context(context)?;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).with_context(context)?;
        let db = Connection::open(dir.join("history.sqlite")).with_context(context)?;
        db.busy_timeout(Duration::from_secs(5))?;
        db.pragma_update(None, "journal_mode", "WAL")
            .with_context(context)?;
        db.execute_batch(SCHEMA).with_context(context)?;
        Ok(Self { db })
    }

    pub fn record_report(&mut self, report: &ProviderUsageReport, at: i64) -> Result<()> {
        let json = serde_json::to_string(report)?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO providers (provider, attempted_at, checked_at, report, error)
             VALUES (?1, ?2, ?2, ?3, NULL)
             ON CONFLICT (provider) DO UPDATE SET attempted_at = excluded.attempted_at,
                 checked_at = excluded.checked_at, report = excluded.report, error = NULL",
            params![report.provider, at, json],
        )?;
        for bucket in &report.buckets {
            let used = bucket
                .used_fraction
                .or_else(|| bucket.remaining_fraction.map(|left| 1.0 - left));
            let Some(used) = used else { continue };
            tx.execute(
                "INSERT OR REPLACE INTO samples VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    report.provider,
                    bucket.id,
                    at,
                    used,
                    reset_seconds(bucket.reset_time.as_deref())
                ],
            )?;
        }
        tx.execute(
            "DELETE FROM samples WHERE at < ?1",
            params![at - RETENTION_SECS],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Keep the last good report and note why the newest check failed.
    pub fn record_error(&self, provider: &str, error: &ErrorDetail, at: i64) -> Result<()> {
        self.db.execute(
            "INSERT INTO providers (provider, attempted_at, error) VALUES (?1, ?2, ?3)
             ON CONFLICT (provider) DO UPDATE SET attempted_at = excluded.attempted_at,
                 error = excluded.error",
            params![provider, at, serde_json::to_string(error)?],
        )?;
        Ok(())
    }

    pub fn latest(&self, provider: &str) -> Result<Latest> {
        let row = self
            .db
            .query_row(
                "SELECT attempted_at, checked_at, report, error FROM providers WHERE provider = ?1",
                [provider],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((attempted_at, checked_at, report, error)) = row else {
            return Ok(Latest::default());
        };
        Ok(Latest {
            attempted_at,
            checked_at,
            report: report.as_deref().map(serde_json::from_str).transpose()?,
            error: error.as_deref().map(serde_json::from_str).transpose()?,
        })
    }

    /// Readings of one limit from `since` on, oldest first.
    pub fn samples(&self, provider: &str, limit_id: &str, since: i64) -> Result<Vec<Sample>> {
        let mut query = self.db.prepare_cached(
            "SELECT at, used, reset_at FROM samples
             WHERE provider = ?1 AND limit_id = ?2 AND at >= ?3 ORDER BY at",
        )?;
        let rows = query.query_map(params![provider, limit_id, since], |row| {
            Ok(Sample {
                at: row.get(0)?,
                used: row.get(1)?,
                reset_at: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

pub fn reset_seconds(value: Option<&str>) -> Option<i64> {
    value
        .and_then(parse_rfc3339)
        .map(|time| time.unix_timestamp())
}
