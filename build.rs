use std::{env, fs, path::PathBuf};

fn main() {
    const FONT_DIR: &str = "CABINET_GROTESK_DIR";
    println!("cargo:rerun-if-env-changed={FONT_DIR}");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }

    let (source, names) = match env::var_os(FONT_DIR) {
        Some(dir) => (
            PathBuf::from(dir),
            [
                "CabinetGrotesk-Regular.otf",
                "CabinetGrotesk-Bold.otf",
                "FFL.txt",
            ],
        ),
        None => (
            PathBuf::from("assets/fonts"),
            ["Geist-Regular.ttf", "Geist-SemiBold.ttf", "Geist-OFL.txt"],
        ),
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    let license_name = concat!("ui-font-", env!("CARGO_PKG_VERSION"), "-license.txt");
    for (name, destination) in
        names
            .into_iter()
            .zip(["ui-regular.font", "ui-heading.font", license_name])
    {
        let file = source.join(name);
        println!("cargo:rerun-if-changed={}", file.display());
        fs::copy(&file, output.join(destination))
            .unwrap_or_else(|error| panic!("Could not prepare {}: {error}", file.display()));
    }
}
