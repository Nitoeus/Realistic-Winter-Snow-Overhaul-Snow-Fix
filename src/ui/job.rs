//! Runs the installation on a background thread.

use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;

use eframe::egui;
use snow_fix_installer::payload::Payload;
use snow_fix_installer::services::installer::{self, InstallError, InstallReport};

pub type JobResult = Result<InstallReport, InstallError>;

pub struct Job {
    /// Bits of an `f32` between 0 and 1.
    progress: Arc<AtomicU32>,
    cancel: Arc<AtomicBool>,
    result: mpsc::Receiver<JobResult>,
}

impl Job {
    pub fn start(
        context: egui::Context,
        payload: Arc<Payload>,
        game: PathBuf,
        output: PathBuf,
    ) -> Self {
        let progress = Arc::new(AtomicU32::new(0));
        let cancel = Arc::new(AtomicBool::new(false));
        let (sender, result) = mpsc::channel();

        let (shared_progress, shared_cancel) = (progress.clone(), cancel.clone());
        thread::spawn(move || {
            let outcome = installer::install(&payload, &game, &output, &shared_cancel, |value| {
                shared_progress.store(value.to_bits(), Ordering::Relaxed);
                context.request_repaint();
            });
            // Sending fails only when the window is already closed.
            let _ = sender.send(outcome);
            context.request_repaint();
        });
        Self {
            progress,
            cancel,
            result,
        }
    }

    pub fn progress(&self) -> f32 {
        f32::from_bits(self.progress.load(Ordering::Relaxed))
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    /// The outcome, once the job has ended.
    pub fn poll(&self) -> Option<JobResult> {
        match self.result.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(io::Error::other(
                "the installation stopped unexpectedly",
            )
            .into())),
        }
    }
}
