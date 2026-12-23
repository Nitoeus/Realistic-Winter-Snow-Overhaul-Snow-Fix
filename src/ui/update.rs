//! Tells the player about a newer release.

use std::sync::mpsc;
use std::thread;

use eframe::egui::{Context, Ui};
use snow_fix_installer::services::update::{self, Version};

use super::widgets::{accent_button, card, text};
use super::{InstallerApp, preview, theme};

enum State {
    Checking(mpsc::Receiver<State>),
    Failed,
    Latest,
    Available(Version),
    /// The player chose to update later.
    Dismissed(Version),
}

pub struct UpdateNotice(State);

impl UpdateNotice {
    /// Asks GitHub in the background.
    pub fn start(context: &Context) -> Self {
        if let Some(version) = preview::newer_version() {
            return Self(State::Available(version));
        }
        if preview::language().is_some() {
            return Self(State::Latest);
        }
        let (sender, result) = mpsc::channel();
        let context = context.clone();
        thread::spawn(move || {
            let state = match update::check() {
                Ok(Some(version)) => State::Available(version),
                Ok(None) => State::Latest,
                Err(_) => State::Failed,
            };
            // Sending fails only when the window is already closed.
            let _ = sender.send(state);
            context.request_repaint();
        });
        Self(State::Checking(result))
    }

    pub fn poll(&mut self) {
        let State::Checking(result) = &self.0 else {
            return;
        };
        if let Ok(state) = result.try_recv() {
            self.0 = state;
        }
    }
}

impl InstallerApp {
    pub(super) fn update_card(&mut self, ui: &mut Ui) {
        let State::Available(version) = self.update.0 else {
            return;
        };
        let texts = &self.texts;
        let title = texts.format("update.available", &[("version", &version.to_string())]);
        let later = card(ui, &title, |ui| {
            let current = texts.format("update.current", &[("version", update::CURRENT)]);
            text(ui, &current, theme::TEXT_MUTED);
            ui.horizontal_wrapped(|ui| {
                if accent_button(ui, texts.get("update.open_page")).clicked() {
                    // Explorer refusing to open is not worth an error screen.
                    let _ = update::open_page(version);
                }
                ui.button(texts.get("update.later")).clicked()
            })
            .inner
        });
        if later {
            self.update.0 = State::Dismissed(version);
        }
    }

    pub(super) fn version_line(&self, ui: &mut Ui) {
        let texts = &self.texts;
        let status = match &self.update.0 {
            State::Checking(_) => texts.get("update.checking").to_owned(),
            State::Failed => texts.get("update.failed").to_owned(),
            State::Latest => texts.get("update.latest").to_owned(),
            State::Available(version) | State::Dismissed(version) => {
                texts.format("update.available", &[("version", &version.to_string())])
            }
        };
        let version = texts.format("update.version", &[("version", update::CURRENT)]);
        text(ui, &format!("{version} · {status}"), theme::TEXT_MUTED);
    }
}
