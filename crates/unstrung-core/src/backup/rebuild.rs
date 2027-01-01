//! A chats file from a zip is never used as it is: it can hold triggers,
//! views and settings that its maker chose. Its rows go into a new chats
//! file that this app made, and only known settings with a valid value go along.

use super::*;

/// The chats file of the zip, in the staging folder, until `rebuild` ends.
pub(super) const INCOMING: &str = "incoming.db";

/// Settings of this install, not of the data. `keep_own_settings` carries
/// them over a Replace, and a backup never brings them.
const OWN: [&str; 9] = [
    PASSWORD,
    LAST_BACKUP,
    REMINDER_CLOCK,
    "update_check",
    crate::autobackup::FOLDER,
    crate::autobackup::DONE,
    crate::autobackup::TRIED,
    crate::autobackup::FAILED,
    crate::autobackup::MISSING,
];

/// The value to save for a setting from a backup. `None`: not one that a
/// backup may bring, or a bad value. A new setting stays out until it is here.
fn setting(key: &str, value: &str) -> Option<String> {
    let one_of = |allowed: &[&str]| allowed.contains(&value).then(|| value.to_owned());
    match key {
        "first_run" => one_of(&["pending", "done", "existing"]),
        "starters_version" => digits(value).then(|| value.to_owned()),
        "character_growth" | "notify_done" => one_of(&["on", "off"]),
        // The window falls back to the default for a value it does not know.
        "ui_theme" | "ui_text_size" | "ui_motion" => (value.len() <= 20
            && value.bytes().all(|b| b.is_ascii_lowercase()))
        .then(|| value.to_owned()),
        "chat_model" => crate::catalog::check_tag(value).ok(),
        "image_model" => crate::pictures::catalog::model(value).map(|m| m.id.clone()),
        "advanced_json" => serde_json::from_str::<crate::catalog::Advanced>(value)
            .ok()
            .filter(|a| a.check().is_ok())
            .and_then(|a| serde_json::to_string(&a).ok()),
        _ => None,
    }
}

/// Makes the staged chats file from `INCOMING`, and deletes that one.
pub(super) async fn rebuild(dir: &Path, key: &crate::vault::DataKey) -> Result<()> {
    let incoming = dir.join(INCOMING);
    // Brings an older backup up to this version. It also drops triggers and
    // views before the migrations write anything.
    Db::open(&incoming, key).await?.close().await;
    let clean = Db::open(&dir.join(DATABASE), key).await?;
    let copied = async {
        for (name, value) in clean.copy_rows_from(&incoming, key).await? {
            match setting(&name, &value) {
                Some(value) => clean.set_meta(&name, &value).await?,
                None => log::info!("the backup import leaves out the setting {name:?}"),
            }
        }
        Ok(())
    }
    .await;
    clean.close().await;
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", incoming.display()));
    }
    // Copies that `Db::open` makes before a migration.
    let _ = std::fs::remove_dir_all(dir.join("backups"));
    copied
}

/// Before a Replace: the settings of this install go into the opened
/// backup, so the backup password and the automatic backup do not stop
/// without a word.
pub async fn keep_own_settings(live: &Db, paths: &AppPaths, id: &str) -> Result<()> {
    let (dir, _) = staging(paths, id)?;
    let file = dir.join(DATABASE);
    if !file.exists() {
        return Err(Error::Invalid("this backup is no longer open".into()));
    }
    let staged = Db::open(&file, &staging_key(paths, &dir)?).await?;
    let result = async {
        for name in OWN {
            if let Some(value) = live.meta(name).await? {
                staged.set_meta(name, &value).await?;
            }
        }
        Ok(())
    }
    .await;
    staged.close().await;
    result
}
