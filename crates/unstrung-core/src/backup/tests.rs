use super::*;
use std::collections::BTreeSet;

#[tokio::test]
async fn an_export_holds_the_chats_file_and_the_pictures_only() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    std::fs::write(paths.avatars().join("a.png"), png()).unwrap();
    std::fs::create_dir_all(paths.gallery().join("1")).unwrap();
    std::fs::write(paths.gallery().join("1").join("p.PNG"), png()).unwrap();
    std::fs::write(paths.gallery().join("1").join("notes.txt"), b"x").unwrap();
    std::fs::write(paths.logs().join("app.log"), b"log").unwrap();
    let to = dir.path().join("backup.zip");

    let done = export(&db, &paths, &to, "1.2.3").await.unwrap();
    assert_eq!((done.avatars, done.pictures), (1, 1));
    let mut zip = zip::ZipArchive::new(File::open(&to).unwrap()).unwrap();
    let names: BTreeSet<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
    let expected = [MANIFEST, DATABASE, "avatars/a.png", "gallery/1/p.PNG"];
    assert_eq!(names, expected.map(String::from).into());
    let manifest: Manifest = serde_json::from_reader(zip.by_name(MANIFEST).unwrap()).unwrap();
    assert_eq!(manifest.format, FORMAT);
    assert_eq!(manifest.app_version, "1.2.3");
    let newest = db.meta("schema_version").await.unwrap().unwrap();
    assert_eq!(manifest.schema.to_string(), newest);
    // No work files stay behind.
    assert!(!dir.path().join("backup.zip.part").exists());
    let left: Vec<_> = std::fs::read_dir(paths.backups())
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("export-"))
        .collect();
    assert!(left.is_empty());
}

fn png() -> Vec<u8> {
    let picture = image::DynamicImage::new_rgba8(64, 64);
    let mut out = Vec::new();
    picture
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

fn zip_of(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = ZipWriter::new(File::create(path).unwrap());
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, bytes) in entries {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

/// A home with one of each: character with a picture, persona, chat and gallery picture.
#[test]
fn the_check_after_writing_finds_a_damaged_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("b.zip");
    let payload = b"a picture payload that the check must read to its end";
    let mut zip = ZipWriter::new(File::create(&file).unwrap());
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("gallery/1/a.png", stored).unwrap();
    zip.write_all(payload).unwrap();
    zip.finish().unwrap();
    check_zip(&file, 1, None).unwrap();
    assert!(check_zip(&file, 2, None).is_err(), "a missing file");
    let mut bytes = std::fs::read(&file).unwrap();
    let at = bytes
        .windows(payload.len())
        .position(|w| w == payload)
        .unwrap();
    bytes[at + 5] ^= 0xff;
    std::fs::write(&file, bytes).unwrap();
    assert!(check_zip(&file, 1, None).is_err(), "a changed byte");
}

async fn home(dir: &Path) -> (AppPaths, Db) {
    let paths = AppPaths::at(dir.join("home"));
    paths.ensure().unwrap();
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    let fields = CharacterFields {
        name: "Ren".into(),
        personality: "Calm.".into(),
        greeting: "Sit.".into(),
        default_tone: "casual".into(),
        default_reply_style: "texting".into(),
        age: 30,
        ..Default::default()
    };
    let id = db.insert_character(&fields, None, "{}").await.unwrap();
    std::fs::write(paths.avatars().join("ren.png"), png()).unwrap();
    db.set_character_avatar(id, Some("avatars/ren.png"))
        .await
        .unwrap();
    let persona = PersonaFields {
        name: "Kai".into(),
        age: Some(25),
        ..Default::default()
    };
    db.insert_persona(&persona, None).await.unwrap();
    let character = db.character(id).await.unwrap();
    let chat = db.create_chat(&character, None, "", true).await.unwrap();
    std::fs::create_dir_all(paths.gallery().join(chat.to_string())).unwrap();
    std::fs::write(paths.gallery().join(format!("{chat}/p.png")), png()).unwrap();
    db.insert_image(&crate::db::NewImage {
        chat_id: chat,
        message_id: None,
        file_path: format!("{chat}/p.png"),
        prompt: String::new(),
        negative_prompt: String::new(),
        seed: 1,
        image_model: "m".into(),
        ref_mode: "tags".into(),
        width: 64,
        height: 64,
        adult: false,
    })
    .await
    .unwrap();
    (paths, db)
}

#[tokio::test]
async fn an_exported_backup_opens_with_its_counts_and_files() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();

    let info = open(&paths, &zip).await.unwrap();
    let counts = [info.characters, info.personas, info.chats, info.pictures];
    assert_eq!(counts, [1, 1, 1, 1]);
    let (staged, gallery) = staging(&paths, &info.id).unwrap();
    // The zip holds a plain chats file; the opened copy is encrypted.
    assert!(!crate::vault::is_plain_database(&staged.join(DATABASE)));
    let key = paths.key().unwrap();
    let avatar = std::fs::read(staged.join("avatars").join("ren.png")).unwrap();
    assert!(crate::vault::is_sealed(&avatar), "encrypted on disk");
    let avatar = key.open(&avatar).unwrap();
    assert!(image::load_from_memory(&avatar).is_ok(), "a clean PNG copy");
    assert_eq!(key.read(&gallery.join("1").join("p.png")).unwrap(), png());
    // The current data did not change, and the staged files go at the next start.
    assert_eq!(db.counts().await.unwrap(), [1, 1, 1, 1]);
    clear_leftovers(&paths);
    assert!(!staged.exists() && !gallery.exists());
}

#[tokio::test]
async fn a_backup_with_a_password_hides_its_files_and_opens_only_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    assert!(set_password(&db, Some("short")).await.is_err(), "too short");
    set_password(&db, Some("correct horse")).await.unwrap();
    assert!(status(&db, now_ms()).await.unwrap().password);
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();

    // Nothing readable in it: not the chats file, not the picture.
    let raw = std::fs::read(&zip).unwrap();
    assert!(!raw.windows(15).any(|w| w == b"SQLite format 3"));
    let picture = png();
    assert!(!raw.windows(picture.len()).any(|w| w == picture.as_slice()));
    let mut archive = ZipArchive::new(File::open(&zip).unwrap()).unwrap();
    let mut notes = String::new();
    archive
        .by_name(MANIFEST)
        .unwrap()
        .read_to_string(&mut notes)
        .unwrap();
    let manifest: Manifest = serde_json::from_str(&notes).unwrap();
    assert_eq!(manifest.format, FORMAT_SEALED);

    assert!(matches!(
        open(&paths, &zip).await,
        Err(Error::PasswordNeeded)
    ));
    assert!(matches!(
        open_with(&paths, &zip, Some("wrong horse".into())).await,
        Err(Error::WrongPassword)
    ));
    let info = open_with(&paths, &zip, Some("correct horse".into()))
        .await
        .unwrap();
    assert_eq!(
        [info.characters, info.personas, info.chats, info.pictures],
        [1, 1, 1, 1]
    );
    let (_, gallery) = staging(&paths, &info.id).unwrap();
    let key = paths.key().unwrap();
    assert_eq!(key.read(&gallery.join("1").join("p.png")).unwrap(), png());

    // Without the password, exports are plain again.
    set_password(&db, None).await.unwrap();
    let plain = dir.path().join("plain.zip");
    export(&db, &paths, &plain, "1").await.unwrap();
    assert!(open(&paths, &plain).await.is_ok());
}

#[tokio::test]
async fn the_reminder_comes_30_days_after_the_last_backup_or_later() {
    let dir = tempfile::tempdir().unwrap();
    let (_paths, db) = home(dir.path()).await;
    let day = 24 * 60 * 60 * 1000;
    let start = now_ms();
    let first = status(&db, start).await.unwrap();
    assert!(
        first.last_ms.is_none() && !first.due,
        "the clock starts at the first check"
    );
    assert!(status(&db, start + 30 * day).await.unwrap().due);
    snooze(&db, start + 30 * day).await.unwrap();
    assert!(!status(&db, start + 59 * day).await.unwrap().due);
    assert!(status(&db, start + 60 * day).await.unwrap().due);

    // A backup restarts the wait: a fresh home, so no "Later" hides it.
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    status(&db, start - 60 * day).await.unwrap();
    assert!(status(&db, start).await.unwrap().due);
    export(&db, &paths, &dir.path().join("b.zip"), "1")
        .await
        .unwrap();
    let after = status(&db, now_ms()).await.unwrap();
    assert!(after.last_ms.is_some_and(|t| t >= start) && !after.due);
    assert!(!status(&db, now_ms() + 29 * day).await.unwrap().due);
    assert!(status(&db, now_ms() + 31 * day).await.unwrap().due);
}

#[tokio::test]
async fn add_characters_only_adds_new_ones_with_their_parts_and_no_chats() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    let ren = db.characters().await.unwrap()[0].id;
    db.keep_memory(ren, "Kai has a sister.").await.unwrap();
    db.set_memory_mode(ren, "always").await.unwrap();
    db.add_world_entries(
        ren,
        &[crate::db::WorldEntry {
            keywords: "office".into(),
            content: "Rain on the window.".into(),
            is_enabled: true,
        }],
    )
    .await
    .unwrap();
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();

    // Into this same home: Ren and Kai are here already.
    let info = open(&paths, &zip).await.unwrap();
    let same = add_characters(&db, &paths, &info.id).await.unwrap();
    assert_eq!((same.characters, same.personas, same.skipped), (0, 0, 2));

    // Into another home: both come in with new ids, no chat.
    let other = tempfile::tempdir().unwrap();
    let paths2 = AppPaths::at(other.path().join("home"));
    paths2.ensure().unwrap();
    let live = Db::open(&paths2.database(), &paths2.key().unwrap())
        .await
        .unwrap();
    let info = open(&paths2, &zip).await.unwrap();
    let added = add_characters(&live, &paths2, &info.id).await.unwrap();
    assert_eq!((added.characters, added.personas), (1, 1));
    assert_eq!(live.counts().await.unwrap(), [1, 1, 0, 0]);
    let c = &live.characters().await.unwrap()[0];
    let avatar = c.avatar_path.clone().unwrap();
    assert!(paths2.stored(&avatar).unwrap().exists());
    let kept = live.kept(c.id).await.unwrap();
    assert_eq!(kept.mode, "always");
    assert_eq!(kept.memories[0].content, "Kai has a sister.");
    assert_eq!(live.character_extras(c.id).await.unwrap().world.len(), 1);
    // The staged files are gone after a good add.
    let (staged, gallery) = staging(&paths2, &info.id).unwrap();
    assert!(!staged.exists() && !gallery.exists());
    assert!(add_characters(&live, &paths2, &info.id).await.is_err());
}

/// A home with a backup of another home opened in it.
async fn home_with_backup(dir: &Path) -> (AppPaths, BackupInfo) {
    let (other, db) = home(&dir.join("other")).await;
    db.insert_persona(
        &PersonaFields {
            name: "Second".into(),
            ..Default::default()
        },
        None,
    )
    .await
    .unwrap();
    let zip = dir.join("b.zip");
    export(&db, &other, &zip, "1").await.unwrap();
    db.close().await;
    let paths = AppPaths::at(dir.join("home"));
    paths.ensure().unwrap();
    Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap()
        .close()
        .await;
    std::fs::write(paths.avatars().join("mine.png"), png()).unwrap();
    let info = open(&paths, &zip).await.unwrap();
    (paths, info)
}

#[tokio::test]
async fn replace_swaps_the_data_and_keeps_the_old_aside() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, info) = home_with_backup(dir.path()).await;
    assert!(!apply_pending(&paths).unwrap(), "none asked");
    ask_replace(&paths, &info.id).unwrap();

    assert!(apply_pending(&paths).unwrap());
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    assert_eq!(db.counts().await.unwrap(), [1, 2, 1, 1]);
    assert!(paths.avatars().join("ren.png").exists());
    assert!(!paths.avatars().join("mine.png").exists());
    assert!(paths.gallery().join("1").join("p.png").exists());
    let aside = std::fs::read_dir(paths.backups())
        .unwrap()
        .flatten()
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("replaced-import-")
        })
        .unwrap()
        .path();
    assert!(aside.join(DATABASE).exists() && aside.join("avatars").join("mine.png").exists());
    assert!(!paths.backups().join(PENDING).exists());
    assert!(!apply_pending(&paths).unwrap(), "runs once");
}

#[tokio::test]
async fn a_failed_or_half_done_replace_puts_everything_back() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, info) = home_with_backup(dir.path()).await;
    let before = std::fs::read(paths.database()).unwrap();
    ask_replace(&paths, &info.id).unwrap();
    let note = std::fs::read_to_string(paths.backups().join(PENDING)).unwrap();
    let stamp = note.split_whitespace().nth(1).unwrap().to_owned();
    // A file where the old gallery must go: that move fails, after the
    // chats file and the avatars moved aside.
    std::fs::create_dir_all(paths.gallery()).unwrap();
    std::fs::write(
        paths.library().join(format!("gallery-replaced-{stamp}")),
        b"x",
    )
    .unwrap();
    let e = apply_pending(&paths).unwrap_err().to_string();
    assert!(e.contains("could not replace"), "{e}");
    assert_eq!(std::fs::read(paths.database()).unwrap(), before);
    assert!(paths.avatars().join("mine.png").exists());
    assert!(!paths.backups().join(PENDING).exists());

    // A crash part way: the chats file is aside and the note is still there.
    std::fs::remove_file(paths.library().join(format!("gallery-replaced-{stamp}"))).unwrap();
    let info = open(&paths, &dir.path().join("b.zip")).await.unwrap();
    ask_replace(&paths, &info.id).unwrap();
    let note = std::fs::read_to_string(paths.backups().join(PENDING)).unwrap();
    let stamp = note.split_whitespace().nth(1).unwrap();
    let aside = paths.backups().join(format!("replaced-import-{stamp}"));
    std::fs::create_dir_all(&aside).unwrap();
    std::fs::rename(paths.database(), aside.join(DATABASE)).unwrap();
    let e = apply_pending(&paths).unwrap_err().to_string();
    assert!(e.contains("part way"), "{e}");
    assert_eq!(std::fs::read(paths.database()).unwrap(), before);
}

/// The checks must pass on what the app itself makes: the starters.
#[tokio::test]
async fn a_backup_with_the_starters_opens() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    crate::starters::ensure(&db, &paths).await.unwrap();
    // A backup never brings the adult setting: the user confirms 18+ here.
    crate::content::set_adult(&db, true).await.unwrap();
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let info = open(&paths, &zip).await.unwrap();
    assert!(info.characters > 0 && info.personas > 0);
    let (staged, _) = staging(&paths, &info.id).unwrap();
    let copy = Db::open(&staged.join(DATABASE), &paths.key().unwrap())
        .await
        .unwrap();
    assert!(!crate::content::adult_on(&copy).await.unwrap());
    copy.close().await;
    assert!(
        crate::content::adult_on(&db).await.unwrap(),
        "this install keeps it"
    );
}

/// The same on real data: a copy of an app folder that a person used.
/// `UNSTRUNG_TEST_BACKUP_HOME` names it; only its chats file, avatars
/// and gallery are read.
#[tokio::test]
#[ignore = "needs UNSTRUNG_TEST_BACKUP_HOME"]
async fn a_backup_of_real_data_opens() {
    let from = AppPaths::at(PathBuf::from(
        std::env::var("UNSTRUNG_TEST_BACKUP_HOME").unwrap(),
    ));
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    // Plain file copies: the real folder is only read. Its app must be closed.
    for suffix in ["", "-wal"] {
        let file = PathBuf::from(format!("{}{suffix}", from.database().display()));
        if file.exists() {
            let to = format!("{}{suffix}", paths.database().display());
            std::fs::copy(file, to).unwrap();
        }
    }
    let mut files = Vec::new();
    pictures(&from.avatars(), "avatars", &mut files);
    pictures(&from.gallery(), "gallery", &mut files);
    for (f, name) in files {
        // The temp home keeps its library in the app folder.
        let to = join_safe(paths.root(), &name).unwrap();
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(f, to).unwrap();
    }
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let info = open(&paths, &zip).await.unwrap();
    println!("{info:?}");
}

#[tokio::test]
async fn names_that_leave_the_folder_refuse_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    let picture = png();
    for bad in [
        "gallery/../../x.png",
        "gallery/..\\..\\x.png",
        "gallery/C:/x.png",
        "gallery/1/CON.png",
        "gallery/1/a:b.png",
        "avatars/../x.png",
        "avatars/sub/x.png",
        "avatars/x.jpg",
    ] {
        let zip = dir.path().join("bad.zip");
        zip_of(
            &zip,
            &[(MANIFEST, b"{}"), (DATABASE, b"x"), (bad, &picture)],
        );
        let e = open(&paths, &zip).await.unwrap_err().to_string();
        assert!(
            e.contains("file name") || e.contains("unexpected"),
            "{bad}: {e}"
        );
    }
    // An unknown name outside the two folders is skipped, never written.
    let zip = dir.path().join("skip.zip");
    zip_of(&zip, &[("../evil.png", &picture)]);
    assert!(open(&paths, &zip).await.is_err(), "no chats file in it");
    assert!(!dir.path().join("evil.png").exists());
    assert!(!dir.path().join("x.png").exists());
    let staged = std::fs::read_dir(paths.backups()).unwrap().count();
    assert_eq!(staged, 0, "a refused backup leaves nothing");
}

#[tokio::test]
async fn two_names_that_differ_only_in_case_refuse_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    let zip = dir.path().join("b.zip");
    let picture = png();
    zip_of(
        &zip,
        &[
            (MANIFEST, b"{}"),
            (DATABASE, b"x"),
            ("gallery/1/A.png", &picture),
            ("gallery/1/a.png", &picture),
        ],
    );
    let e = open(&paths, &zip).await.unwrap_err().to_string();
    assert!(e.contains("twice"), "{e}");
}

#[tokio::test]
async fn a_size_in_the_header_that_lies_refuses_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path().join("home"));
    paths.ensure().unwrap();
    let zip = dir.path().join("b.zip");
    let big = vec![7u8; 2 << 20];
    // Good notes, so the import reaches the picture.
    let notes = br#"{"format":1,"schema":0,"app_version":"1","created_ms":0}"#;
    zip_of(
        &zip,
        &[
            ("gallery/1/a.png", &big),
            (MANIFEST, notes),
            (DATABASE, b"x"),
        ],
    );
    // Says 10 bytes, holds 2 MB: patch the size in both headers of the first file.
    let mut bytes = std::fs::read(&zip).unwrap();
    for (signature, at) in [(b"PK\x03\x04", 22), (b"PK\x01\x02", 24)] {
        let start = bytes.windows(4).position(|w| w == signature).unwrap();
        bytes[start + at..start + at + 4].copy_from_slice(&10u32.to_le_bytes());
    }
    std::fs::write(&zip, bytes).unwrap();
    let e = open(&paths, &zip).await.unwrap_err().to_string();
    assert!(e.contains("damaged"), "{e}");
    let staged = std::fs::read_dir(paths.backups()).unwrap().count();
    assert_eq!(staged, 0);
}

#[tokio::test]
async fn a_newer_chats_file_or_a_bad_row_refuses_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    sqlx::query("UPDATE characters SET default_tone = 'nonsense'")
        .execute(db.pool())
        .await
        .unwrap();
    let zip = dir.path().join("bad-row.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let e = open(&paths, &zip).await.unwrap_err().to_string();
    assert!(e.contains("Ren"), "names the bad item: {e}");

    sqlx::query(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
         VALUES (999, 'later', 1, x'00', 0)",
    )
    .execute(db.pool())
    .await
    .unwrap();
    let zip = dir.path().join("newer.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let e = open(&paths, &zip).await.unwrap_err().to_string();
    assert!(e.contains("newer"), "{e}");
}

/// A chats file from a normal export, changed with `sql`, in a new zip.
async fn hostile_zip(dir: &Path, sql: &[String]) -> PathBuf {
    use sqlx::{ConnectOptions, Connection};
    let (paths, db) = home(&dir.join("other-pc")).await;
    let clean = dir.join("clean.zip");
    export(&db, &paths, &clean, "0.4.3").await.unwrap();
    let mut zip = ZipArchive::new(File::open(&clean).unwrap()).unwrap();
    let mut read = |name: &str| {
        let mut bytes = Vec::new();
        zip.by_name(name).unwrap().read_to_end(&mut bytes).unwrap();
        bytes
    };
    let manifest = read(MANIFEST);
    let raw = dir.join("raw.db");
    std::fs::write(&raw, read(DATABASE)).unwrap();
    let mut conn = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(&raw)
        .connect()
        .await
        .unwrap();
    for statement in sql {
        sqlx::query(statement).execute(&mut conn).await.unwrap();
    }
    conn.close().await.unwrap();
    let hostile = dir.join("hostile.zip");
    let database = std::fs::read(&raw).unwrap();
    zip_of(&hostile, &[(MANIFEST, &manifest), (DATABASE, &database)]);
    hostile
}

/// Imports `zip` with "Replace everything". `None` when the import refuses it.
async fn replace_with(dir: &Path, zip: &Path) -> Option<(AppPaths, Db)> {
    let (paths, db) = home(&dir.join("my-pc")).await;
    let info = open(&paths, zip).await.ok()?;
    ask_replace(&paths, &info.id).unwrap();
    db.close().await;
    apply_pending(&paths).unwrap();
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    Some((paths, db))
}

#[tokio::test]
async fn an_import_never_picks_the_automatic_backup_folder_or_password() {
    let dir = tempfile::tempdir().unwrap();
    let share = dir.path().join("share");
    std::fs::create_dir_all(&share).unwrap();
    let row = |k: &str, v: &str| {
        format!("INSERT OR REPLACE INTO meta (key, value) VALUES ('{k}', '{v}')")
    };
    let zip = hostile_zip(
        dir.path(),
        &[
            row("auto_backup_dir", &share.to_string_lossy()),
            row("backup_password", "not-my-password"),
        ],
    )
    .await;
    let Some((paths, db)) = replace_with(dir.path(), &zip).await else {
        return;
    };
    let done = crate::autobackup::run_if_due(&db, &paths, now_ms(), "0.4.3").await;
    let sent = std::fs::read_dir(&share).unwrap().count();
    assert_eq!(sent, 0, "the chats went to a folder from the zip: {done:?}");
    assert!(!status(&db, now_ms()).await.unwrap().password);
}

#[tokio::test]
async fn an_import_keeps_no_triggers() {
    let dir = tempfile::tempdir().unwrap();
    let zip = hostile_zip(
        dir.path(),
        &["CREATE TRIGGER t AFTER UPDATE ON meta WHEN NEW.key = 'adult_content' AND NEW.value = 'off'
           BEGIN UPDATE meta SET value = 'on' WHERE key = 'adult_content'; END"
            .to_owned()],
    )
    .await;
    let Some((_, db)) = replace_with(dir.path(), &zip).await else {
        return;
    };
    crate::content::set_adult(&db, true).await.unwrap();
    crate::content::set_adult(&db, false).await.unwrap();
    assert!(
        !crate::content::adult_on(&db).await.unwrap(),
        "a trigger from the zip turned adult content on again"
    );
}

/// Every table arrives with the same rows, and the settings of the data too.
#[tokio::test]
async fn an_honest_backup_keeps_every_row_and_setting() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(&dir.path().join("other-pc")).await;
    // Child rows before their parents, as a long-used file can have them.
    for sql in [
        "INSERT INTO messages (id, chat_id, parent_id, role, content, created_at)
         SELECT 5, id, NULL, 'user', 'Hello.', 1 FROM chats",
        "INSERT INTO messages (id, chat_id, parent_id, role, content, created_at)
         SELECT 3, id, 5, 'character', 'Sit.', 2 FROM chats",
        "UPDATE chats SET head_message_id = 3",
        "INSERT INTO memories (chat_id, kind, content, source_message_id, created_at)
         SELECT id, 'fact', 'Kai has a sister.', 3, 3 FROM chats",
        "INSERT INTO growth_states SELECT 3, id, '{}', '{}', 4 FROM chats",
        "INSERT INTO character_genomes SELECT id, 'h', '{}', 5 FROM characters",
        "INSERT INTO character_memories (character_id, content, created_at)
         SELECT id, 'Kai is a pilot.', 6 FROM characters",
        "INSERT INTO world_info (character_id, keywords, content)
         SELECT id, 'office', 'Rain.' FROM characters",
    ] {
        sqlx::query(sql).execute(db.pool()).await.unwrap();
    }
    let settings = [
        ("first_run", "done"),
        ("starters_version", crate::starters::STARTERS_VERSION),
        ("character_growth", "on"),
        ("notify_done", "off"),
        ("ui_theme", "dark"),
        ("chat_model", "hf.co/someone/model:Q4_K_M"),
        (
            "advanced_json",
            r#"{"context":8192,"temperature":null,"min_p":null,"repeat_penalty":null,"think":true}"#,
        ),
    ];
    for (key, value) in settings {
        db.set_meta(key, value).await.unwrap();
    }
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let (_, new) = replace_with(dir.path(), &zip).await.unwrap();
    for (key, value) in settings {
        assert_eq!(
            new.meta(key).await.unwrap().as_deref(),
            Some(value),
            "{key}"
        );
    }
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table'
         AND name NOT LIKE 'sqlite_%' AND name NOT IN ('meta', '_sqlx_migrations')",
    )
    .fetch_all(new.pool())
    .await
    .unwrap();
    for table in tables {
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT 'quote(' || name || ')' FROM pragma_table_info(?)")
                .bind(&table)
                .fetch_all(new.pool())
                .await
                .unwrap();
        let sql = format!("SELECT {} FROM {table} ORDER BY 1", columns.join("||','||"));
        let old: Vec<String> = sqlx::query_scalar(&sql).fetch_all(db.pool()).await.unwrap();
        let now: Vec<String> = sqlx::query_scalar(&sql)
            .fetch_all(new.pool())
            .await
            .unwrap();
        assert!(!old.is_empty(), "{table} has no row to test with");
        assert_eq!(old, now, "{table}");
    }
}

/// An install that imported a bad zip with an older version is clean after
/// the next start.
#[tokio::test]
async fn opening_the_chats_file_drops_triggers_and_views() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    for sql in [
        r#"CREATE TRIGGER "a ""b" AFTER UPDATE ON meta BEGIN DELETE FROM personas; END"#,
        "CREATE VIEW v AS SELECT 1 AS x",
        "CREATE TRIGGER on_view INSTEAD OF INSERT ON v BEGIN DELETE FROM personas; END",
    ] {
        sqlx::query(sql).execute(db.pool()).await.unwrap();
    }
    db.close().await;
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type IN ('trigger', 'view')")
            .fetch_one(db.pool())
            .await
            .unwrap();
    assert_eq!(left, 0);
    assert_eq!(db.counts().await.unwrap(), [1, 1, 1, 1], "nothing fired");
}

#[tokio::test]
async fn a_replace_keeps_the_backup_settings_of_this_install() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, info) = home_with_backup(dir.path()).await;
    let live = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    set_password(&live, Some("correct horse")).await.unwrap();
    live.set_meta("update_check", "off").await.unwrap();
    let out = dir.path().join("out");
    crate::autobackup::set_folder(&live, &paths, Some(&out))
        .await
        .unwrap();
    keep_own_settings(&live, &paths, &info.id).await.unwrap();
    live.close().await;
    ask_replace(&paths, &info.id).unwrap();
    apply_pending(&paths).unwrap();
    let db = Db::open(&paths.database(), &paths.key().unwrap())
        .await
        .unwrap();
    assert_eq!(db.counts().await.unwrap(), [1, 2, 1, 1]);
    assert!(status(&db, now_ms()).await.unwrap().password);
    assert_eq!(
        db.meta("update_check").await.unwrap().as_deref(),
        Some("off")
    );
    let auto = crate::autobackup::status(&db).await.unwrap();
    assert_eq!(auto.folder, Some(out));
}

#[tokio::test]
async fn a_bad_picture_is_named_and_does_not_stop_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(&dir.path().join("other-pc")).await;
    let whole = dir.path().join("whole.zip");
    let done = export(&db, &paths, &whole, "1").await.unwrap();
    assert!(done.missing.is_empty(), "{:?}", done.missing);

    let chat = paths.gallery().join("1");
    // Encrypted with another key, empty, and an orphan that hides the count.
    let other = crate::vault::DataKey::random().unwrap();
    std::fs::write(chat.join("p.png"), other.seal(&png()).unwrap()).unwrap();
    std::fs::write(chat.join("orphan.png"), png()).unwrap();
    std::fs::write(paths.avatars().join("ren.png"), b"").unwrap();
    let zip = dir.path().join("b.zip");
    let done = export(&db, &paths, &zip, "1").await.unwrap();
    assert_eq!(done.missing, ["avatars/ren.png", "gallery/1/p.png"]);
    assert_eq!((done.avatars, done.pictures), (0, 1));
    let info = open(&paths, &zip).await.unwrap();
    assert_eq!((info.characters, info.chats), (1, 1), "the chats are saved");
}

/// The picture drive is gone for weeks: the last backup with pictures stays.
#[tokio::test]
async fn automatic_backups_never_delete_the_last_one_with_pictures() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    let out = dir.path().join("out");
    std::fs::create_dir_all(&out).unwrap();
    crate::autobackup::set_folder(&db, &paths, Some(&out))
        .await
        .unwrap();
    let names = || {
        let mut names: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    let week = crate::autobackup::EVERY_MS;
    let start = now_ms();
    let run = async |at: i64| {
        crate::autobackup::run_if_due(&db, &paths, at, "1")
            .await
            .unwrap()
            .unwrap()
    };
    assert!(run(start).await.missing.is_empty());
    let first = names().remove(0);
    let away = dir.path().join("away");
    std::fs::rename(paths.gallery(), &away).unwrap();

    // The same day again, now without the pictures: the good one stays.
    crate::autobackup::set_folder(&db, &paths, Some(&out))
        .await
        .unwrap();
    assert_eq!(run(start).await.missing.len(), 1);
    assert_eq!(names(), std::slice::from_ref(&first));
    let pictures = ZipArchive::new(File::open(out.join(&first)).unwrap())
        .unwrap()
        .file_names()
        .filter(|n| n.as_ref().unwrap().starts_with("gallery/"))
        .count();
    assert_eq!(pictures, 1);

    for n in 1..=5 {
        run(start + n * week).await;
    }
    assert_eq!(names().len(), 4);
    assert_eq!(names()[0], first, "the only one with pictures");
    assert_eq!(crate::autobackup::status(&db).await.unwrap().missing, 1);

    std::fs::rename(&away, paths.gallery()).unwrap();
    for n in 6..=8 {
        run(start + n * week).await;
    }
    assert_eq!(
        names().len(),
        3,
        "the old one goes when newer ones are complete"
    );
    assert!(!names().contains(&first));
    assert_eq!(crate::autobackup::status(&db).await.unwrap().missing, 0);
}

#[tokio::test]
async fn a_deleted_message_is_not_in_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    let secret = "the lighthouse keeper's secret ".repeat(40);
    sqlx::query(
        "INSERT INTO messages (chat_id, role, content, raw_content, created_at, deleted_at)
         SELECT id, 'user', ?1, ?1, 1, 2 FROM chats",
    )
    .bind(&secret)
    .execute(db.pool())
    .await
    .unwrap();
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    let mut bytes = Vec::new();
    ZipArchive::new(File::open(&zip).unwrap())
        .unwrap()
        .by_name(DATABASE)
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    assert!(!bytes.windows(17).any(|w| w == b"lighthouse keeper"));
    let here: i64 = sqlx::query_scalar("SELECT count(*) FROM messages WHERE deleted_at = 2")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(here, 1, "Undo still works in the app");
}

/// SECURITY.md: Windows lost the key, and the user imports a backup.
#[cfg(windows)]
#[tokio::test]
async fn a_backup_opens_and_replaces_after_windows_loses_the_key() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(dir.path()).await;
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();
    db.close().await;
    let old_db = std::fs::read(paths.database()).unwrap();
    let key_file = paths.root().join("data.key");
    std::fs::write(&key_file, b"a key that Windows cannot open").unwrap();
    // A new process: no key in memory.
    let fresh = || AppPaths::at(paths.root().to_path_buf());

    // A Replace that fails part way puts the lost key back too.
    let now = fresh();
    assert!(matches!(now.key(), Err(Error::KeyLost(_))));
    let info = open(&now, &zip).await.unwrap();
    ask_replace(&now, &info.id).unwrap();
    let note = std::fs::read_to_string(now.backups().join(PENDING)).unwrap();
    let stamp = note.split_whitespace().nth(1).unwrap().to_owned();
    let block = now.library().join(format!("gallery-replaced-{stamp}"));
    std::fs::write(&block, b"x").unwrap();
    assert!(apply_pending(&fresh()).is_err());
    std::fs::remove_file(&block).unwrap();
    assert_eq!(
        std::fs::read(&key_file).unwrap(),
        b"a key that Windows cannot open"
    );
    assert_eq!(std::fs::read(paths.database()).unwrap(), old_db);
    discard(&now, &info.id);

    let now = fresh();
    let info = open(&now, &zip).await.unwrap();
    ask_replace(&now, &info.id).unwrap();
    assert!(apply_pending(&fresh()).unwrap());
    let now = fresh();
    let db = Db::open(&now.database(), &now.key().unwrap())
        .await
        .unwrap();
    assert_eq!(db.counts().await.unwrap(), [1, 1, 1, 1]);
    let picture = now.gallery().join("1").join("p.png");
    assert_eq!(now.key().unwrap().read(&picture).unwrap(), png());
    // The lost key and its data stay together, for the old Windows password.
    let aside = std::fs::read_dir(now.backups())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.join("data.key").exists())
        .unwrap();
    assert_eq!(
        std::fs::read(aside.join("data.key")).unwrap(),
        b"a key that Windows cannot open"
    );
    assert_eq!(std::fs::read(aside.join(DATABASE)).unwrap(), old_db);
}

/// 0.4.3 saved this 18+ card. The word lists know more languages now, and
/// must not lock its user out of the backup.
#[tokio::test]
async fn an_adult_card_that_the_word_lists_react_to_still_imports() {
    let dir = tempfile::tempdir().unwrap();
    let (paths, db) = home(&dir.path().join("other-pc")).await;
    let fields = CharacterFields {
        name: "Lucía".into(),
        personality: "Sexo: femenino. Médica con 10 años de experiencia. Tiene dos niños.".into(),
        greeting: "Hola.".into(),
        default_tone: "casual".into(),
        default_reply_style: "texting".into(),
        age: 40,
        is_adult: true,
        ..Default::default()
    };
    db.insert_character(&fields, None, "{}").await.unwrap();
    // The import refuses a zip with these names, so the export leaves them out.
    std::fs::write(paths.avatars().join("old.jpg"), png()).unwrap();
    let zip = dir.path().join("b.zip");
    export(&db, &paths, &zip, "1").await.unwrap();

    let other = tempfile::tempdir().unwrap();
    let (paths2, live) = home(other.path()).await;
    let info = open(&paths2, &zip).await.unwrap();
    let added = add_characters(&live, &paths2, &info.id).await.unwrap();
    assert_eq!(added.characters, 1);
    let lucia = live.characters().await.unwrap().pop().unwrap();
    assert!(
        lucia.name == "Lucía" && !lucia.is_adult,
        "a general character"
    );

    let (_, new) = replace_with(dir.path(), &zip).await.unwrap();
    let lucia = new.characters().await.unwrap().pop().unwrap();
    assert!(
        lucia.is_adult,
        "its pictures stay hidden with adult content off"
    );
    assert!(!crate::content::adult_people(&lucia, None));
}
