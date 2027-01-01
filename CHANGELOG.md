# Changes

Each release lists what changed for the people who use Unstrung. When you
make a change that users notice, add a line under "Unreleased". Before a
release, rename "Unreleased" to the version number, for example "## 0.2.1".
The release workflow copies that section into the release notes, and it
stops when the section is missing.

## Unreleased

## 0.4.4

- Security: this version fixes a problem with backups that someone else made. If you ever imported one, read the [security advisory](https://github.com/Codex-Crusader/unstrung/security/advisories/GHSA-j9hm-3gc7-698h) and look at your backup settings.
- Import backup is stricter about what it takes: your data and the known settings. Replace everything keeps the backup password, the automatic backup and the update setting of this PC.
- You can now import a backup in safe start. Before, if Windows lost the key to your data, Unstrung told you to import a backup, but there was no way to do it.
- A picture that is missing or damaged no longer stops a backup or goes missing without a word. The backup saves everything else and names the pictures that are not in it.
- The automatic backup never deletes the last backup that has all your pictures, also when your picture drive is away for weeks.
- A deleted message is now really deleted: after one hour, or when you start Unstrung again. Before, its text stayed in the chats file and went into every backup.
- The checks that keep people under 18 out of sexual content now also know common words in Spanish, Portuguese, French, German, Italian, Russian, Hindi, Chinese, Japanese and Korean. Before, they knew only English.

## 0.4.3

- Security update of serde_json to 1.0.157 (RUSTSEC-2026-0650). Before, a character card or a chat file that someone made for this purpose could crash Unstrung when you imported it. Now Unstrung refuses the file.
- Uninstalling no longer says that Unstrung is running when it is closed. Before, the uninstaller counted any program that was reading the Unstrung file, such as a Windows service or a virus scan, as a running Unstrung. It then stopped, or closed that other program. Now it checks for Unstrung itself, and waits a moment if another program uses the file. The installer and the updates use the same check.
- On a PC with two graphics chips, Unstrung now prefers the dedicated card. Before, it took the one that reported the most memory, and integrated graphics can report more than a small dedicated card. If pictures were set up without the card, Unstrung offers the faster picture engine on the Pictures screen.
- A character with an almost empty description is now much less likely to act like a cafe worker. Before, the model filled the gaps with the same coffee shop and rain. Now the character makes up less, talks about what you say, and leaves more for you to decide. For a character of their own, one or two sentences of personality still help most.
- The character form marks each required field with an asterisk. If you press Save or Test chat too early, it names the fields that are still empty and goes to the first one. A tip tells you when a character has too little text for the AI to know what scenes fit. The persona form marks its required name in the same way.
- Settings now has five tabs: General, Characters, Storage, Backups and Help. Before, everything was on one long page, and the backups were in the middle of Storage.
- Adult content is still off until you turn it on. When you do, a pop-up now asks if you are sure and if you are 18 or older, and it starts on "Keep it off".
- A short tour after the first setup shows what each part of Unstrung is for. You can skip it at any time, and open it again in Settings > Help.
- It is easier to use a chat model that is not in our list. On the Models screen, open "Use your own chat model", paste a link from ollama.com or huggingface.co, and Unstrung shows the size and if it fits your PC before it downloads anything. It also tells you when a model runs only on the internet or cannot chat. You can still import a GGUF file.
- The log now lists every graphics card that Unstrung finds, so a diagnostic report shows them all.

## 0.4.2

- Security updates of two libraries: cookie 0.18.3 (RUSTSEC-2026-0594) and url 2.5.9 (RUSTSEC-2026-0592). We found no way to reach either problem in Unstrung, but the fixed versions are now in the app.

## 0.4.1

- Memory no longer saves half a fact. Before, when the model ran out of room in the middle of a fact, the Memory panel could show a cut fact such as "Kai's", and later replies saw it too.
- Memory saves fewer invented facts. A fact must now use your own words, in any form, except for one new word at most. Before, the model could save an event that you never wrote, such as "The pawnbroker was killed three days ago".
- A reply no longer follows half of a request. Before a reply, Unstrung asks the model whether you left a request open. When that short answer was cut, the reply could get half a sentence as its hint.
- The app is built with Control Flow Guard, a Windows protection that makes some memory attacks harder.

## 0.4.0

- New setting: Settings > Characters > Character growth. It is off until you turn it on. With it on, characters remember how you treat them in each chat. They warm up when you are kind, do not forgive at once after you hurt them, and come around after you make amends. A rewind, a regenerate or a new branch takes the feelings back to that point in the chat.
- With Character growth on, Unstrung takes about 2 seconds after each reply to note what changed, while you read. On a PC without a graphics card it takes longer, but still less than a reply.
- The first start of 0.4.0 adds two tables to your chats file, and Unstrung keeps a copy of the file from before that in its backups folder. After the update, an older version of Unstrung cannot open your chats.

## 0.3.2

- Model downloads now use the proxy from Windows Settings also when HTTP_PROXY is set. Only a set HTTPS_PROXY replaces it, because the chat engine downloads over HTTPS.
- A backup import now stops with a clear message when the drive with the app folder is not connected. Before, it skipped the free space check.
- Restoring a copy of your chats, and importing a backup, now wait a few seconds when an antivirus scan holds a file, instead of failing at once.

## 0.3.1

- Safe start now has a Check for updates button. When Unstrung cannot open your chats, or stops at every start, the version that fixes it is one click away. Before, you had to find it and download it yourself.
- When Unstrung cannot start at all, its message now also gives the page where you can download a newer version.

## 0.3.0

- If Unstrung cannot start, for example when its window cannot open or an earlier window does not answer, a message box now says what to do. Before, it closed without a word.
- An engine update, a finished download, a backup export and a models move no longer fail when an antivirus scan holds a new file for a moment.
- Setup no longer warns about the folder when your Windows user name has letters outside English. Pictures work from such folders.
- A full disk, and a folder that Windows Security blocks (Controlled folder access), now get their own messages that say what to do.
- The first setup screen says that setup downloads the chat AI once, and that chats then work without the internet.
- On a school or office network with a proxy set in Windows Settings, setup, picture model and chat model downloads now go through that proxy. Before, they failed.
- Safety: a card or persona that gives an age under 18 in plain words, such as "She is 15." or "I'm 16", now keeps the chat and its pictures general, as "15 years old" already did.
- Security: a backup from someone else can no longer make Unstrung use more than 256 MiB of memory to check its password, and an import now stops at 128 GiB and always leaves 2 GiB free on the disk. The app log no longer holds any story text.
- Screens, setup steps, menus and the picture viewer now ease in instead of appearing at once. The Windows setting and Settings > Reduce motion turn this off.
- Home reminds you to make a backup when you have chats and made no backup in 30 days. Its button makes the backup right there. Settings shows the date of the last backup.
- The Pictures grid loads small copies of the pictures, so a large gallery scrolls faster and uses less memory.
- For an app that stays open for days: the daily copy of the chats, the end of "Recently deleted" after 7 days, the update check and the log size limit now work without a restart. A bug report made right after the log rotates still has the last lines. After three engine crashes in a row Unstrung still stops restarting the engine, but a crash after ten good minutes no longer counts toward that limit.
- The first reply after a long pause no longer fails with a timeout on a slow PC. When the model was unloaded after 30 idle minutes, Unstrung now waits up to 5 minutes for the model to load and read the chat again. Stop still ends the wait at once.
- The chat engine's own log stays small while the app runs for weeks.
- A backup can no longer miss pictures when a library move or Free up space starts while it runs. These now ask you to wait until the backup ends. You can go on chatting while a backup runs.
- Each backup is read back and checked after it is written, so a bad write shows as an error at once.
- Automatic backup: in Settings > Storage, pick a folder, and Unstrung makes a backup there once a week and keeps the 3 newest. If the folder is missing, for example on an unplugged drive, Settings shows why and Unstrung tries again 6 hours later.
- Chats that stay in "Recently deleted" past 7 days no longer leave empty folders behind.
- Long chats stay smooth while a reply streams: the messages above the reply no longer draw again for every new word.
- Import a chat from SillyTavern: in a chat, open Chats and click "Import a chat", then pick a .jsonl chat file. It becomes a new chat with this character. Unstrung checks each message as it checks the messages that you type, and a file with a message that it refuses is not imported.
- Search in messages: on the Chats page, type 3 letters or more (2 for Chinese, Japanese and other text outside ASCII), and the 50 newest messages that hold the text show below the chats. Click one to open its chat at that message, also when it is on another branch.
- A very long chat, such as an imported one with thousands of messages, opens in half a second and stays smooth while you type. The chat shows the newest 200 messages, and a button above them shows earlier ones. Before, a chat of 20,000 messages froze the window for seconds.
- Save a chat as text: on the Chats page, the download button next to a chat saves the messages that you see as a Markdown file, with the name of who wrote each one.
- Settings > Storage shows your chats in numbers: chats, messages and pictures for each character.
- Backup password: in Settings > Storage, set a password, and every backup is encrypted with it, also the automatic ones. To import such a backup, Unstrung asks for its password. If you forget the password, nobody can open the backup. Backups without a password open as before. Version 0.2.0 cannot open an encrypted backup and says that the file is not a backup that it can read.
- Easier to use with a keyboard and easier to read: Escape in a message menu returns to its button, buttons and the ... button of a message are larger targets, placeholder text has enough contrast, and Reduce motion keeps the typing dots and the search hit ring visible. Checkboxes, scrollbars and selected text follow the theme, and chat previews no longer show the * marks.
- Dependency updates, including new versions of the encryption libraries. Files that 0.2.0 encrypted open as before.
- The release's SHA256SUMS.txt now works with `sha256sum -c` on Linux and in WSL. Before, its Windows line end made the check fail.

## 0.2.0

### Before you update

- Your chats and pictures are now encrypted on disk. The first start of 0.2.0 encrypts the data that 0.1.0 saved. After that, version 0.1.0 cannot open your data, so you cannot go back to it.
- Windows keeps the key for your Windows user account on this PC. To move to a new PC, or before you reinstall Windows, go to Settings and click Export everything. On the new system, click Import backup. The backup zip is not encrypted, so keep it in a safe place.

### New

- Encryption: the chats file uses SQLCipher (AES-256), and the pictures use AES-256-GCM. The daily copies of the chats file and an opened backup are encrypted too. The window no longer keeps pictures in its disk cache.
- A stricter limit on sexual content that involves anyone under 18. Card text, persona text and your own messages now count, not only the replies.
- The window can open only the app's own pages, and folder commands accept only folders that you picked.
- Loading screens while data opens, and a crash screen with Reload and Copy details instead of a blank window.
- Snip the strings: a small game to play while a model downloads.
- Bug reports: Settings has Copy diagnostic report, and the issue form at github.com/Codex-Crusader/unstrung/issues asks for it. The report holds no chat text and no user name.

## 0.1.0

- The first public release.
