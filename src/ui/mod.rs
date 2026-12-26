//! The installer window.

mod game;
mod job;
mod preview;
mod removal;
mod screens;
pub mod theme;
mod update;
mod widgets;
mod window_edge;

use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{
    self, Align, CentralPanel, ColorImage, Frame, Layout, Margin, Panel, RichText, ScrollArea,
    TextureHandle, TextureOptions, Ui, vec2,
};
use eframe::icon_data::from_png_bytes;
use snow_fix_installer::payload::Payload;
use snow_fix_installer::services::game_locator;
use snow_fix_installer::services::installer::{InstallError, InstallReport, PACKAGE_NAME};

use self::game::SelectedGame;
use self::job::Job;
use self::removal::Removal;
use self::update::UpdateNotice;
use crate::i18n::{Language, Texts};
use crate::settings::Settings;

const BANNER: &[u8] = include_bytes!("../../assets/banner.png");
/// Windows error for a file that another program keeps open.
const SHARING_VIOLATION: i32 = 32;

enum Screen {
    Setup,
    Installing(Job),
    Done(InstallReport),
    Failed(InstallError),
    Removal(Removal),
}

pub struct InstallerApp {
    payload: Arc<Payload>,
    language: Language,
    texts: Texts,
    banner: TextureHandle,
    game: Option<SelectedGame>,
    /// The last folder the player picked did not contain the game.
    invalid_choice: bool,
    output: Option<PathBuf>,
    screen: Screen,
    update: UpdateNotice,
}

impl InstallerApp {
    pub fn new(context: &egui::Context, payload: Arc<Payload>) -> Self {
        theme::apply(context);
        window_edge::remove();
        let banner = from_png_bytes(BANNER).expect("embedded banner is valid");
        let size = [banner.width as usize, banner.height as usize];
        let banner = context.load_texture(
            "banner",
            ColorImage::from_rgba_unmultiplied(size, &banner.rgba),
            TextureOptions::LINEAR,
        );
        let language = preview::language()
            .or(Settings::load().language)
            .unwrap_or_else(Language::detect);
        Self {
            game: game_locator::find_game().map(|folder| SelectedGame::inspect(folder, &payload)),
            output: preview::mod_folder().or_else(game_locator::mod_folder),
            payload,
            language,
            texts: Texts::load(language),
            banner,
            invalid_choice: false,
            screen: Screen::Setup,
            update: UpdateNotice::start(context),
        }
    }

    fn set_language(&mut self, language: Language) {
        self.language = language;
        self.texts = Texts::load(language);
        // Forgetting the choice is acceptable; failing to switch is not.
        let _ = Settings {
            language: Some(language),
        }
        .save();
    }

    fn choose_game(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.invalid_choice = !game_locator::is_game_folder(&folder);
        if !self.invalid_choice {
            self.game = Some(SelectedGame::inspect(folder, &self.payload));
        }
    }

    fn choose_output(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            self.output = Some(folder);
        }
    }

    fn start(&mut self, context: &egui::Context) {
        let (Some(game), Some(output)) = (&self.game, &self.output) else {
            return;
        };
        self.screen = Screen::Installing(Job::start(
            context.clone(),
            self.payload.clone(),
            game.folder.clone(),
            output.clone(),
        ));
    }

    fn is_installed(&self) -> bool {
        self.output
            .as_ref()
            .is_some_and(|folder| folder.join(PACKAGE_NAME).is_file())
    }

    fn open_output(&self) {
        if let Some(folder) = &self.output {
            // Explorer missing or refusing to open is not worth an error screen.
            let _ = std::process::Command::new("explorer").arg(folder).spawn();
        }
    }

    fn error_text(&self, error: &InstallError) -> String {
        let texts = &self.texts;
        match error {
            InstallError::WrongGameVersion { found, expected } => {
                texts.format("error.version", &[("found", found), ("expected", expected)])
            }
            InstallError::UnknownGameVersion(_) => texts.get("error.unknown_version").to_owned(),
            InstallError::NothingToPatch => texts.get("error.nothing_to_patch").to_owned(),
            InstallError::GameFile { archive, .. } => {
                texts.format("error.game_file", &[("archive", &format!("{archive}.scs"))])
            }
            InstallError::Cancelled => texts.get("error.cancelled").to_owned(),
            InstallError::Output(error) => match error.kind() {
                io::ErrorKind::StorageFull => texts.get("error.disk_full").to_owned(),
                _ if is_in_use(error) => texts.get("error.in_use").to_owned(),
                _ => texts.format("error.output", &[("reason", &error.to_string())]),
            },
        }
    }

    fn language_switch(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            for language in Language::ALL.into_iter().rev() {
                let selected = self.language == language;
                let color = if selected {
                    theme::ON_ACCENT
                } else {
                    theme::TEXT
                };
                let label = RichText::new(language.native_name()).color(color);
                if ui.selectable_label(selected, label).clicked() && !selected {
                    self.set_language(language);
                }
            }
        });
    }

    fn header(&mut self, ui: &mut Ui) {
        self.language_switch(ui);
        ui.vertical_centered(|ui| {
            let size = self.banner.resolution_vec2();
            let scale = (ui.available_width() / size.x).min(1.0);
            ui.add(egui::Image::new((self.banner.id(), size * scale)).corner_radius(theme::RADIUS));
            ui.add_space(theme::SPACE_SMALL);
            ui.heading(self.texts.get("app.title"));
            ui.label(RichText::new(self.texts.get("app.subtitle")).color(theme::TEXT_MUTED));
        });
        ui.add_space(theme::SPACE);
    }
}

impl eframe::App for InstallerApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.update.poll();
        if let Screen::Installing(job) = &self.screen
            && let Some(outcome) = job.poll()
        {
            self.screen = outcome.map_or_else(Screen::Failed, Screen::Done);
        }

        let panel = Frame::new()
            .fill(theme::BACKGROUND)
            .inner_margin(Margin::same(16));
        if matches!(self.screen, Screen::Setup) {
            Panel::bottom("install")
                .frame(panel)
                .show_separator_line(false)
                .default_size(theme::PRIMARY_BUTTON_HEIGHT + 32.0)
                .show(ui, |ui| centered(ui, |ui| self.setup_actions(ui)));
        }
        CentralPanel::default().frame(panel).show(ui, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                centered(ui, |ui| {
                    self.header(ui);
                    self.show_screen(ui);
                });
            });
        });
    }
}

/// Whether another program, usually the game, keeps the mod file open.
fn is_in_use(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::PermissionDenied
        || error.raw_os_error() == Some(SHARING_VIOLATION)
}

/// Keeps content readable on wide windows by limiting its width.
fn centered(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let width = ui.available_width().min(theme::CONTENT_WIDTH);
    let side = (ui.available_width() - width) / 2.0;
    ui.horizontal_top(|ui| {
        ui.add_space(side);
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            content(ui);
        });
    });
}
