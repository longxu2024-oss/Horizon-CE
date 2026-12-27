//! The mods the launcher ships inside itself (`launcher/bundled-mods/`).
//!
//! A version is installed whole from its archive, so these can't be part of the download: they are
//! written into the folder once it is in place ([`crate::backend::install_as`]), and a folder that
//! already holds them unchanged is left alone. Nothing is fetched for them.
use horizon_platform::mod_package::mod_list;
use std::path::Path;

/// A mod the launcher ships: its id (its folder in `horizon-mods/`) and its `horizon-mod.toml`.
pub struct Bundled {
    pub id: &'static str,
    manifest: &'static str,
}

/// The mods every version installed gets.
pub const BUNDLED: &[Bundled] = &[Bundled {
    id: "via_compat",
    manifest: include_str!("../bundled-mods/via_compat/horizon-mod.toml"),
}];

/// Writes the bundled mods into the game folder `game_dir` (`horizon-mods/<id>/horizon-mod.toml`),
/// each only when it is missing or differs from the one this launcher ships.
pub fn install(game_dir: &Path) -> Result<(), String> {
    for bundled in BUNDLED {
        let dir = game_dir.join(mod_list::DIR).join(bundled.id);
        let path = dir.join(horizon_platform::mod_package::manifest::MANIFEST);
        if std::fs::read_to_string(&path).is_ok_and(|text| text == bundled.manifest) {
            continue;
        }
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        std::fs::write(&path, bundled.manifest).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_platform::mod_package::{content::Content, manifest::Package};

    fn game_dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    /// The mod's folder, as [`install`] writes it.
    fn folder(game: &Path, bundled: &Bundled) -> std::path::PathBuf {
        game.join(mod_list::DIR).join(bundled.id)
    }

    #[test]
    fn every_bundled_mod_is_a_package_the_game_reads() {
        let game = game_dir();
        install(game.path()).unwrap();
        for bundled in BUNDLED {
            let dir = folder(game.path(), bundled);
            let package = Package::read(&dir).unwrap();
            assert_eq!(package.manifest.id, bundled.id);
            assert!(package.manifest.native.is_none());
            Content::read(&dir, &package.manifest).unwrap();
        }
    }

    #[test]
    fn an_edited_manifest_is_written_again() {
        let game = game_dir();
        install(game.path()).unwrap();
        let bundled = &BUNDLED[0];
        let dir = folder(game.path(), bundled);
        let path = dir.join(horizon_platform::mod_package::manifest::MANIFEST);
        std::fs::write(&path, "id = \"mine\"\n").unwrap();
        install(game.path()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), bundled.manifest);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    }
}
