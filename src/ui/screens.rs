//! The installation screens: setup, installing, done and failed.

use eframe::egui::{ProgressBar, Ui};
use snow_fix_installer::services::installer::InstallReport;

use super::removal::Removal;
use super::widgets::{
    card, card_with_action, chip, choice_button, primary_button, secondary_button, text,
    wide_button,
};
use super::{InstallerApp, Screen, theme};

impl InstallerApp {
    pub(super) fn show_screen(&mut self, ui: &mut Ui) {
        match &self.screen {
            Screen::Setup => self.setup_screen(ui),
            Screen::Installing(job) => {
                let progress = job.progress();
                let cancelled = card(ui, self.texts.get("install.running"), |ui| {
                    let percent = format!("{:.0}%", progress * 100.0);
                    ui.add(
                        ProgressBar::new(progress)
                            .fill(theme::ACCENT)
                            .corner_radius(theme::RADIUS)
                            .desired_height(theme::SPACE_LARGE),
                    );
                    ui.label(percent);
                    wide_button(ui, self.texts.get("action.cancel")).clicked()
                });
                if cancelled {
                    job.cancel();
                }
            }
            Screen::Done(report) => {
                let report = report.clone();
                self.done_screen(ui, &report);
            }
            Screen::Failed(error) => {
                let message = self.error_text(error);
                card(ui, self.texts.get("error.title"), |ui| {
                    text(ui, &message, theme::DANGER)
                });
                self.back_button(ui);
            }
            Screen::Removal(_) => self.removal_screen(ui),
        }
    }

    fn setup_screen(&mut self, ui: &mut Ui) {
        self.update_card(ui);
        self.game_switch(ui);
        self.game_card(ui);
        self.maps_card(ui);
        self.output_card(ui);
        self.version_line(ui);
    }

    fn game_switch(&mut self, ui: &mut Ui) {
        let mut chosen = self.active;
        ui.columns(self.games.len(), |columns| {
            for (index, (ui, setup)) in columns.iter_mut().zip(&self.games).enumerate() {
                if choice_button(ui, setup.game().name(), index == self.active).clicked() {
                    chosen = index;
                }
            }
        });
        self.active = chosen;
        ui.add_space(theme::SPACE_SMALL);
    }

    /// The main buttons, kept visible below the scrolling setup screen.
    pub(super) fn setup_actions(&mut self, ui: &mut Ui) {
        if !self.active().has_snow_fix() {
            self.install_button(ui, "action.install");
            return;
        }
        ui.columns_const(|[left, right]| {
            // Removing must stay possible when the game version is not supported.
            if secondary_button(left, self.texts.get("action.remove")).clicked() {
                self.screen = Screen::Removal(Removal::Confirm);
            }
            self.install_button(right, "action.reinstall");
        });
    }

    fn install_button(&mut self, ui: &mut Ui, label: &str) {
        let ready = self.active().is_ready();
        if primary_button(ui, self.texts.get(label), ready).clicked() {
            self.start(&ui.ctx().clone());
        }
    }

    fn game_card(&mut self, ui: &mut Ui) {
        let texts = &self.texts;
        let setup = self.active();
        let name = [("game", setup.game().name())];
        let action = if setup.installed.is_some() {
            "action.change"
        } else {
            "action.choose"
        };
        let clicked = card_with_action(ui, texts.get("game.label"), texts.get(action), |ui| {
            if setup.invalid_choice {
                text(ui, &texts.format("game.invalid", &name), theme::DANGER);
            }
            let Some(game) = &setup.installed else {
                text(ui, &texts.format("game.missing", &name), theme::DANGER);
                return;
            };
            text(ui, &game.folder.display().to_string(), theme::TEXT_MUTED);
            match game.version.map(|version| version.to_string()) {
                None => text(ui, texts.get("game.unknown_version"), theme::DANGER),
                Some(version) if game.supported => {
                    text(
                        ui,
                        &texts.format("game.supported", &[("version", &version)]),
                        theme::SUCCESS,
                    );
                }
                Some(version) => {
                    let expected = setup.payload.patches.game_version.as_str();
                    let values = [("version", version.as_str()), ("expected", expected)];
                    text(
                        ui,
                        &texts.format("game.unsupported", &values),
                        theme::DANGER,
                    );
                }
            }
        });
        if clicked {
            self.choose_game();
        }
    }

    fn maps_card(&self, ui: &mut Ui) {
        let Some(game) = &self.active().installed else {
            return;
        };
        card(ui, self.texts.get("maps.label"), |ui| {
            let names = |installed: bool| {
                let maps = game
                    .maps
                    .iter()
                    .filter(move |(_, state)| *state == installed);
                maps.map(|(archive, _)| self.map_name(archive))
                    .collect::<Vec<_>>()
            };
            ui.horizontal_wrapped(|ui| {
                for name in names(true) {
                    chip(ui, &name);
                }
            });
            let missing = names(false).join(", ");
            if !missing.is_empty() {
                let notice = self.texts.format("maps.missing", &[("maps", &missing)]);
                text(ui, &notice, theme::TEXT_MUTED);
            }
            text(ui, self.texts.get("maps.hint"), theme::TEXT_MUTED);
        });
    }

    fn map_name(&self, archive: &str) -> String {
        self.texts.get(&format!("map.{archive}")).to_owned()
    }

    fn output_card(&mut self, ui: &mut Ui) {
        let texts = &self.texts;
        let output = &self.active().output;
        let action = if output.is_some() {
            "action.change"
        } else {
            "action.choose"
        };
        let clicked = card_with_action(ui, texts.get("output.label"), texts.get(action), |ui| {
            let Some(folder) = output else {
                text(ui, texts.get("output.missing"), theme::DANGER);
                return;
            };
            text(ui, &folder.display().to_string(), theme::TEXT_MUTED);
            let hint = texts.format("output.hint", &[("size", self.game_text("size"))]);
            text(ui, &hint, theme::TEXT_MUTED);
        });
        if clicked {
            self.choose_output();
        }
    }

    fn done_screen(&mut self, ui: &mut Ui, report: &InstallReport) {
        card(ui, self.texts.get("done.title"), |ui| {
            text(ui, self.texts.get("done.step_1"), theme::TEXT);
            let main_mod = [("mod", self.game_text("mod"))];
            text(
                ui,
                &self.texts.format("done.step_2", &main_mod),
                theme::TEXT,
            );
            if report.skipped_files > 0 {
                let count = report.skipped_files.to_string();
                let notice = self.texts.format("done.skipped", &[("count", &count)]);
                text(ui, &notice, theme::TEXT_MUTED);
            }
        });
        if primary_button(ui, self.texts.get("action.open_folder"), true).clicked() {
            self.open_output();
        }
        self.back_button(ui);
    }

    pub(super) fn back_button(&mut self, ui: &mut Ui) {
        if wide_button(ui, self.texts.get("action.back")).clicked() {
            self.screen = Screen::Setup;
        }
    }
}
