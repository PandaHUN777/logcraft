use std::path::Path;

use crate::config::{save_config, Config};
use crate::error::ChangelogError;

pub fn run() -> Result<(), ChangelogError> {
    let config_path = Path::new(".changelog.yml");

    if config_path.exists() {
        eprintln!("Warning: .changelog.yml already exists, skipping creation.");
    } else {
        let config = Config::default();
        save_config(&config)?;
        println!("Created .changelog.yml");
    }

    let config = crate::config::load_config()?;

    let unreleased = Path::new(&config.unreleased_dir);
    if !unreleased.exists() {
        std::fs::create_dir_all(unreleased)?;
        println!("Created {}/", config.unreleased_dir);
    }

    let released = Path::new(&config.released_dir);
    if !released.exists() {
        std::fs::create_dir_all(released)?;
        println!("Created {}/", config.released_dir);
    }

    Ok(())
}
