#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod cloud;
#[cfg(windows)]
mod i18n;
#[cfg(windows)]
mod store;
#[cfg(windows)]
mod ui;
#[cfg(windows)]
mod worker;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    app::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This version of Defalt's Steam Cloud Manager requires Windows.");
    std::process::exit(1);
}
