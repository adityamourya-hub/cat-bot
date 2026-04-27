use crate::config::EyesConfig;
use crate::error::{OmniNekoError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::{Child, Command};

/// A single screen snapshot captured by the Eyes sidecar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub timestamp: DateTime<Utc>,
    pub ocr_text: String,
    pub active_app: Option<String>,
    pub active_window: Option<String>,
    pub screenshot_path: Option<PathBuf>,
}

impl Snapshot {
    pub fn new(ocr_text: impl Into<String>) -> Self {
        Self {
            timestamp: Utc::now(),
            ocr_text: ocr_text.into(),
            active_app: None,
            active_window: None,
            screenshot_path: None,
        }
    }

    pub fn with_app(mut self, app: impl Into<String>) -> Self {
        self.active_app = Some(app.into());
        self
    }

    pub fn with_window(mut self, window: impl Into<String>) -> Self {
        self.active_window = Some(window.into());
        self
    }
}

/// Manages the screenpipe sidecar process.
pub struct Sidecar {
    config: EyesConfig,
    child: Option<Child>,
}

impl Sidecar {
    pub fn new(config: EyesConfig) -> Self {
        Self { config, child: None }
    }

    /// Start the screenpipe sidecar if not already running.
    pub async fn start(&mut self) -> Result<()> {
        if self.is_running().await {
            return Ok(());
        }
        let mut cmd = Command::new(&self.config.screenpipe_binary);
        cmd.arg("--port")
            .arg("3030")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let child = cmd.spawn().map_err(|e| {
            OmniNekoError::Eyes {
                context: format!("failed to spawn screenpipe: {}", e),
            }
        })?;
        self.child = Some(child);
        Ok(())
    }

    /// Stop the sidecar process.
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            let _ = child.start_kill();
        }
        Ok(())
    }

    /// Restart the sidecar.
    pub async fn restart(&mut self) -> Result<()> {
        self.stop().await?;
        self.start().await
    }

    /// Check whether the sidecar process is still alive.
    pub async fn is_running(&self) -> bool {
        match &self.child {
            Some(child) => child.id().is_some(),
            None => false,
        }
    }

    /// Return the PID of the sidecar if running.
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().and_then(|c| c.id())
    }
}

/// High-level Eyes API: sidecar lifecycle + snapshot retrieval.
pub struct Eyes {
    sidecar: Sidecar,
    config: EyesConfig,
}

impl Eyes {
    pub fn new(config: EyesConfig) -> Self {
        let sidecar = Sidecar::new(config.clone());
        Self { sidecar, config }
    }

    /// Mutable access to the underlying sidecar for start/stop/restart.
    pub fn sidecar(&mut self) -> &mut Sidecar {
        &mut self.sidecar
    }

    /// Capture an ad-hoc snapshot.
    ///
    /// v1 queries the screenpipe HTTP API at `http://127.0.0.1:3030/snapshot`.
    /// If the sidecar is not running this will return an error.
    pub async fn snapshot(&self) -> Result<Snapshot> {
        let client = reqwest::Client::new();
        let resp = client
            .get("http://127.0.0.1:3030/snapshot")
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
            .map_err(|e| OmniNekoError::Eyes {
                context: format!("snapshot request failed: {}", e),
            })?;

        if !resp.status().is_success() {
            return Err(OmniNekoError::Eyes {
                context: format!("snapshot endpoint returned {}", resp.status()),
            });
        }

        let data: Snapshot = resp.json().await.map_err(|e| OmniNekoError::Eyes {
            context: format!("failed to parse snapshot: {}", e),
        })?;
        Ok(data)
    }

    /// Return the configured snapshot interval in seconds.
    pub fn snapshot_interval(&self) -> u64 {
        self.config.snapshot_interval_secs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::EyesConfig;

    fn eyes_config() -> EyesConfig {
        EyesConfig {
            enabled: true,
            screenpipe_binary: "__nonexistent_binary_for_tests__".into(),
            snapshot_interval_secs: 5,
        }
    }

    // ── Snapshot builder / serde ──
    #[test]
    fn snapshot_builder() {
        let snap = Snapshot::new("hello world")
            .with_app("Safari")
            .with_window("GitHub");
        assert_eq!(snap.ocr_text, "hello world");
        assert_eq!(snap.active_app, Some("Safari".into()));
        assert_eq!(snap.active_window, Some("GitHub".into()));
    }

    #[test]
    fn snapshot_serde_roundtrip() {
        let snap = Snapshot::new("hello")
            .with_app("TestApp")
            .with_window("TestWindow");
        let json = serde_json::to_string(&snap).unwrap();
        let back: Snapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(snap, back);
    }

    #[test]
    fn snapshot_empty_ocr() {
        let snap = Snapshot::new("");
        assert!(snap.ocr_text.is_empty());
        assert!(snap.active_app.is_none());
    }

    // ── Sidecar lifecycle (error paths) ──
    #[tokio::test]
    async fn sidecar_start_fails_when_binary_missing() {
        let mut sidecar = Sidecar::new(eyes_config());
        let result = sidecar.start().await;
        assert!(result.is_err());
        let err_str = format!("{}", result.unwrap_err());
        assert!(err_str.contains("failed to spawn screenpipe"));
    }

    #[tokio::test]
    async fn sidecar_not_running_by_default() {
        let sidecar = Sidecar::new(eyes_config());
        assert!(!sidecar.is_running().await);
        assert!(sidecar.pid().is_none());
    }

    #[tokio::test]
    async fn sidecar_stop_when_not_running_is_ok() {
        let mut sidecar = Sidecar::new(eyes_config());
        assert!(sidecar.stop().await.is_ok());
    }

    #[tokio::test]
    async fn sidecar_restart_when_not_running_fails() {
        let mut sidecar = Sidecar::new(eyes_config());
        let result = sidecar.restart().await;
        assert!(result.is_err());
    }

    // ── Eyes construction ──
    #[test]
    fn eyes_new() {
        let cfg = eyes_config();
        let eyes = Eyes::new(cfg.clone());
        assert_eq!(eyes.snapshot_interval(), cfg.snapshot_interval_secs);
    }

    #[tokio::test]
    async fn eyes_sidecar_access() {
        let cfg = eyes_config();
        let mut eyes = Eyes::new(cfg);
        assert!(!eyes.sidecar().is_running().await);
    }

    #[tokio::test]
    async fn eyes_snapshot_without_sidecar_fails() {
        let eyes = Eyes::new(eyes_config());
        let result = eyes.snapshot().await;
        assert!(result.is_err());
    }

    // ── Snapshot content helpers ──
    #[test]
    fn snapshot_contains_ocr() {
        let snap = Snapshot::new("OCR text here");
        assert!(snap.ocr_text.contains("OCR"));
    }

    #[test]
    fn snapshot_timestamp_is_recent() {
        let snap = Snapshot::new("test");
        let now = Utc::now();
        let diff = now - snap.timestamp;
        assert!(diff.num_seconds() < 5);
    }

    #[test]
    fn snapshot_path_optional() {
        let snap = Snapshot::new("no path");
        assert!(snap.screenshot_path.is_none());
    }
}

