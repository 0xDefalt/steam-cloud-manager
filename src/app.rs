use eframe::egui;

use crate::i18n::Locale;
use crate::ui::home::Home;
use crate::ui::settings;
use crate::ui::shell::{self, Screen};
use crate::ui::theme::{self, Palette};
use crate::worker::Worker;

const TITLE: &str = "Defalt's Steam Cloud Manager";
const LANGUAGE_KEY: &str = "language";

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("DefaltsSteamCloudManager")
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([840.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|creation| {
            theme::configure(&creation.egui_ctx);
            let saved = creation
                .storage
                .and_then(|storage| storage.get_string(LANGUAGE_KEY));
            let locale = Locale::from_preference(saved.as_deref());
            let home = Home::new(Worker::start(creation.egui_ctx.clone())?);
            Ok(Box::new(Manager {
                home,
                locale,
                screen: Screen::Home,
            }))
        }),
    )
}

struct Manager {
    home: Home,
    locale: Locale,
    screen: Screen,
}

impl eframe::App for Manager {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.home.poll(ctx);
        let colors = Palette::for_theme(ctx.theme());
        shell::header(ctx, &colors, TITLE);
        shell::navigation(
            ctx,
            &colors,
            self.locale,
            &mut self.screen,
            !self.home.dialog_is_open(),
        );
        match self.screen {
            Screen::Home => self.home.show(ctx, frame, &colors, self.locale),
            Screen::Settings => settings::show(ctx, &colors, &mut self.locale),
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(LANGUAGE_KEY, self.locale.preference().to_owned());
    }
}
