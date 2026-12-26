//! Reads usage limits through agent-auth's provider adapters.

use crate::store::Store;
use agent_auth_cli::{
    AuthError,
    protocol::{ErrorDetail, ProviderUsageReport, ProviderUsageState},
    providers::ProviderRegistry,
    sandbox::Sandbox,
};
use anyhow::{Context, Result, bail};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::task::JoinSet;

const PROBE_TIMEOUT: Duration = Duration::from_secs(30);

/// A provider this tool tracks, by its agent-auth ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Provider {
    pub id: &'static str,
    pub name: &'static str,
}

pub const PROVIDERS: [Provider; 3] = [
    Provider {
        id: "codex",
        name: "Codex",
    },
    Provider {
        id: "claude",
        name: "Claude",
    },
    Provider {
        id: "agy",
        name: "Antigravity",
    },
];

/// Find a provider by ID, or `antigravity` for `agy`.
pub fn provider(name: &str) -> Option<Provider> {
    let name = name.trim().to_ascii_lowercase();
    let id = if name == "antigravity" { "agy" } else { &name };
    PROVIDERS.into_iter().find(|provider| provider.id == id)
}

pub type Checked = (Provider, Result<ProviderUsageReport, ErrorDetail>);

/// Asks the installed CLIs for their limits.
#[derive(Clone)]
pub struct Collector {
    binaries: BTreeMap<String, PathBuf>,
    scratch: PathBuf,
}

impl Collector {
    /// `binaries` replaces the executables otherwise found on `PATH`. `state_dir` holds the
    /// short-lived files that keep a provider CLI from opening a browser.
    pub fn new(binaries: BTreeMap<String, PathBuf>, state_dir: &Path) -> Self {
        Self {
            binaries,
            scratch: state_dir.join("probe"),
        }
    }

    pub async fn check(&self, providers: &[Provider]) -> Result<Vec<Checked>> {
        let sandbox = Arc::new(
            Sandbox::new_in(&self.scratch, "usage").context("could not prepare the usage check")?,
        );
        let registry = ProviderRegistry::new();
        let mut checks = JoinSet::new();
        for provider in providers.iter().copied() {
            let adapter = registry.get(provider.id)?;
            let binary = self.binaries.get(provider.id).map(PathBuf::as_path);
            let context =
                registry.build_context(adapter.as_ref(), binary, None, Arc::clone(&sandbox));
            checks.spawn(async move {
                let result = match context {
                    Ok(context) => adapter.usage(&context, PROBE_TIMEOUT).await,
                    Err(error) => Err(error),
                };
                (provider, accept(result))
            });
        }
        let mut results = Vec::new();
        while let Some(result) = checks.join_next().await {
            results.push(result.context("a usage check stopped unexpectedly")?);
        }
        Ok(results)
    }
}

/// A report that carries an error is a failed check: it must not replace the last good one.
fn accept(
    result: Result<ProviderUsageReport, AuthError>,
) -> Result<ProviderUsageReport, ErrorDetail> {
    let report = result.map_err(|error| error.to_detail(dirs::home_dir().as_deref()))?;
    if report.status != ProviderUsageState::Error {
        return Ok(report);
    }
    Err(report.error.unwrap_or_else(|| ErrorDetail {
        reason: None,
        code: "provider_failed".into(),
        message: "The provider reported an error without details.".into(),
        retryable: true,
        hint: None,
    }))
}

/// Add the results of a check to the history.
pub fn record(store: &mut Store, results: &[Checked]) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    for (provider, result) in results {
        match result {
            Ok(report) => store.record_report(report, now)?,
            Err(error) => store.record_error(provider.id, error, now)?,
        }
    }
    Ok(())
}

/// Parse repeated `name=path` options.
pub fn parse_binaries<'a>(
    values: impl Iterator<Item = &'a String>,
) -> Result<BTreeMap<String, PathBuf>> {
    let mut binaries = BTreeMap::new();
    for value in values {
        let Some((name, path)) = value.split_once('=').filter(|(_, path)| !path.is_empty()) else {
            bail!("--provider-bin expects NAME=PATH, got {value:?}");
        };
        let Some(provider) = provider(name) else {
            bail!("unknown provider {name:?}; expected codex, claude or antigravity");
        };
        let path = std::path::absolute(path)
            .with_context(|| format!("could not resolve the path in {value:?}"))?;
        binaries.insert(provider.id.to_owned(), path);
    }
    Ok(binaries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(status: ProviderUsageState, error: Option<ErrorDetail>) -> ProviderUsageReport {
        ProviderUsageReport {
            schema_version: 1,
            provider: "agy".into(),
            status,
            plan: None,
            buckets: Vec::new(),
            extra_usage: None,
            error,
        }
    }

    #[test]
    fn failed_reports_are_errors() {
        assert!(accept(Ok(report(ProviderUsageState::Unauthenticated, None))).is_ok());
        let bare = accept(Ok(report(ProviderUsageState::Error, None))).unwrap_err();
        assert_eq!(bare.code, "provider_failed");
        let detail = ErrorDetail {
            code: "timeout".into(),
            ..bare
        };
        let kept = accept(Ok(report(ProviderUsageState::Error, Some(detail)))).unwrap_err();
        assert_eq!(kept.code, "timeout");
        let failed = accept(Err(AuthError::Timeout("slow".into()))).unwrap_err();
        assert_eq!(failed.code, "timeout");
    }

    #[test]
    fn binaries_need_a_known_provider_and_a_path() {
        let parse = |value: &str| parse_binaries([value.to_owned()].iter());
        assert_eq!(
            parse("Antigravity=/opt/agy").unwrap()["agy"],
            PathBuf::from("/opt/agy")
        );
        assert!(parse("codex=bin/codex").unwrap()["codex"].is_absolute());
        assert!(parse("codex").is_err());
        assert!(parse("codex=").is_err());
        assert!(parse("pi=/opt/pi").is_err());
    }
}
