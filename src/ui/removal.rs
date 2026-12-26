//! Removing the installed mod: confirmation, result and errors.

use std::io;

use eframe::egui::Ui;
use snow_fix_installer::services::uninstaller;

use super::widgets::{card, primary_button, text, wide_button};
use super::{InstallerApp, Screen, is_in_use, theme};

pub enum Removal {
    Confirm,
    Done,
    Failed(io::Error),
}

impl InstallerApp {
    pub(super) fn removal_screen(&mut self, ui: &mut Ui) {
        let Screen::Removal(removal) = &self.screen else {
            return;
        };
        let texts = &self.texts;
        match removal {
            Removal::Confirm => {
                card(ui, texts.get("remove.confirm"), |ui| {
                    if let Some(folder) = &self.active().output {
                        text(ui, &folder.display().to_string(), theme::TEXT_MUTED);
                    }
                    text(ui, texts.get("remove.scope"), theme::TEXT);
                });
                let confirmed = primary_button(ui, texts.get("action.confirm_remove"), true);
                let kept = wide_button(ui, texts.get("action.keep"));
                if confirmed.clicked() {
                    self.remove();
                } else if kept.clicked() {
                    self.screen = Screen::Setup;
                }
            }
            Removal::Done => {
                card(ui, texts.get("remove.done"), |ui| {
                    text(ui, texts.get("remove.done_hint"), theme::TEXT);
                });
                self.back_button(ui);
            }
            Removal::Failed(error) => {
                let message = if is_in_use(error) {
                    texts.get("error.in_use").to_owned()
                } else {
                    texts.format("error.remove", &[("reason", &error.to_string())])
                };
                card(ui, texts.get("remove.failed"), |ui| {
                    text(ui, &message, theme::DANGER);
                });
                self.back_button(ui);
            }
        }
    }

    fn remove(&mut self) {
        let Some(folder) = &self.active().output else {
            return;
        };
        let removal = match uninstaller::uninstall(folder) {
            Ok(()) => Removal::Done,
            Err(error) => Removal::Failed(error),
        };
        self.screen = Screen::Removal(removal);
    }
}
