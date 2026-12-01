//! EXPERIMENTAL, user-triggered, read-only EQ readback probe.
//!
//! EarFun Audio 20.1.63 has no EQ getter for TW600 (`docs/apk-feature-audit.md`). This sends
//! the read-only getters of Qualcomm's GAIA v3 Music Processing feature, as defined by the
//! `gaiaclient` library bundled in that APK, so the owner can check on real hardware whether
//! the firmware answers them. It never runs automatically, never writes settings, never
//! changes the EQ shown in the app, and a missing reply does not close the BLE session.

use super::{lock, BackendCore, BackendError, BackendEvent, ProbeWaiter};
use crate::protocol::{self as p, GaiaV3Reply};
use std::time::Duration;
use tokio::sync::oneshot;

const PROBE_REPLY_TIMEOUT: Duration = Duration::from_secs(2);

/// Result of one probe step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeOutcome {
    Response(Vec<u8>),
    Error(Vec<u8>),
    NoReply,
}

impl BackendCore {
    async fn probe_once(&self, command: u8, payload: &[u8]) -> Result<ProbeOutcome, BackendError> {
        struct ProbeClearGuard<'a>(&'a std::sync::Mutex<Option<ProbeWaiter>>);
        impl Drop for ProbeClearGuard<'_> {
            fn drop(&mut self) {
                *lock(self.0) = None;
            }
        }

        let pkt = p::eq_probe_packet(command, payload).map_err(BackendError::Runtime)?;
        let _wire = self.wire_lock.lock().await;
        let (tx, rx) = oneshot::channel();
        *lock(&self.probe) = Some(ProbeWaiter {
            feature: p::GAIA_V3_MUSIC_PROCESSING,
            command,
            tx,
        });
        let _clear = ProbeClearGuard(&self.probe);
        self.write(&pkt).await?;
        let wait = (*lock(&self.request_timeout)).min(PROBE_REPLY_TIMEOUT);
        Ok(match tokio::time::timeout(wait, rx).await {
            Ok(Ok(GaiaV3Reply::Response(data))) => ProbeOutcome::Response(data),
            Ok(Ok(GaiaV3Reply::Error(data))) => ProbeOutcome::Error(data),
            _ => ProbeOutcome::NoReply,
        })
    }

    fn record_probe(&self, name: &str, command: u8, outcome: &ProbeOutcome) {
        let id = p::gaia_v3_command(p::GAIA_V3_MUSIC_PROCESSING, p::GAIA_V3_COMMAND, command);
        let text = match outcome {
            ProbeOutcome::Response(data) => format!(
                "EQ probe {} ({:04X}): response [{}]",
                name,
                id,
                p::hex_encode_spaced(data)
            ),
            ProbeOutcome::Error(data) => format!(
                "EQ probe {} ({:04X}): GAIA error [{}]",
                name,
                id,
                p::hex_encode_spaced(data)
            ),
            ProbeOutcome::NoReply => {
                format!("EQ probe {} ({:04X}): no reply", name, id)
            }
        };
        let dir = if matches!(outcome, ProbeOutcome::Response(_)) {
            "::"
        } else {
            "?"
        };
        self.record(dir, &text);
    }

    /// Run the experimental EQ readback probe and report the raw results in the BLE log.
    /// Stops at the first unanswered command so no further unknown requests pile up.
    pub async fn probe_eq_readback(&self) -> Result<Vec<(String, ProbeOutcome)>, BackendError> {
        let _guard = self.op_lock.lock().await;
        if !self.is_connected() {
            return Err(BackendError::Connection(
                tr!("Chưa kết nối tai nghe.", "Earbuds not connected.").to_string(),
            ));
        }
        self.record(
            "::",
            "EQ probe (experimental): GAIA v3 Music Processing getters, vendor 001D, feature 5",
        );

        let mut results: Vec<(String, ProbeOutcome)> = Vec::new();
        let mut bands: Option<u8> = None;
        let mut stopped = false;
        for &(name, command) in p::EQ_PROBE_STEPS {
            let outcome = self.probe_once(command, &[]).await?;
            self.record_probe(name, command, &outcome);
            if command == 4 {
                if let ProbeOutcome::Response(data) = &outcome {
                    bands = data.first().copied();
                }
            }
            let no_reply = outcome == ProbeOutcome::NoReply;
            results.push((name.to_string(), outcome));
            if no_reply {
                stopped = true;
                break;
            }
        }
        if !stopped {
            if let Some(n) = bands.filter(|n| (1..=32).contains(n)) {
                let name = "GET_USER_SET_CONFIGURATION";
                let command = p::EQ_PROBE_USER_SET_CONFIGURATION;
                let outcome = self.probe_once(command, &[0, n - 1]).await?;
                self.record_probe(name, command, &outcome);
                results.push((name.to_string(), outcome));
            }
        }

        let answered = results
            .iter()
            .filter(|(_, o)| matches!(o, ProbeOutcome::Response(_)))
            .count();
        let errors = results
            .iter()
            .filter(|(_, o)| matches!(o, ProbeOutcome::Error(_)))
            .count();
        let silent = results.len() - answered - errors;
        self.emit_event(BackendEvent::Notice(tr!(
            "Thử đọc EQ xong: {} phản hồi, {} lỗi GAIA, {} không trả lời. Xem dòng “EQ probe” trong Nhật ký BLE.",
            "EQ probe finished: {} responses, {} GAIA errors, {} unanswered. See the “EQ probe” lines in the BLE log.",
            answered,
            errors,
            silent
        )));
        Ok(results)
    }
}
