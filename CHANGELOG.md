# Changelog

## [Unreleased]

## [0.2.0](https://github.com/hu-ja-ja/kura/releases/tag/v0.2.0) - 2026-12-05

## Added
- Add, edit, and move login items to the trash. The vault header has an "Add item" button, and item details show Edit and Delete actions when the server's permissions allow them, with a confirmation before a delete ([a7c6734](https://github.com/hu-ja-ja/kura/commit/a7c6734)).
- The add/edit form covers name, username, password, TOTP seed, URLs with match rules, notes, folder, favorite, and custom text, hidden and boolean fields; the form becomes read-only while saving and keeps its input if the save fails ([a7c6734](https://github.com/hu-ja-ja/kura/commit/a7c6734)).
- Saves are conflict-checked: if the item changed since the form was opened, the save is refused and the form stays open, and an unchanged form is not sent to the server. Fields the form does not show (linked custom fields, passkeys, attachments, autofill settings) are preserved. Only login items are writable; cards, identities, notes, and SSH keys remain display-only ([a7c6734](https://github.com/hu-ja-ja/kura/commit/a7c6734)).
- Password and passphrase generator, with the same character sets, minimums, ambiguous-character option, and word list as the Bitwarden clients. Open it from the vault header to copy a generated value (with the usual clipboard wipe) or from the password field in the form to fill it in; only the options are saved, and the generated value is dropped on lock ([2b12bed](https://github.com/hu-ja-ja/kura/commit/2b12bed)).
- Master-password re-prompt for protected items: opening the details, copying the password, generating the TOTP code, or editing an item your vault marks as protected now asks for the master password, which is verified locally. A wrong answer is reported without closing the prompt ([#19](https://github.com/hu-ja-ja/kura/pull/19)).
- Passport number and license number rows in identity details ([#19](https://github.com/hu-ja-ja/kura/pull/19)).
- Organization hidden-password permissions are honored: when an organization disallows viewing a password, the password, TOTP seed, and hidden custom fields are left out of the detail, the copy actions, and the edit form, with a notice explaining why. Saving such an item leaves those values unchanged ([#19](https://github.com/hu-ja-ja/kura/pull/19)).

## Fixed
- Locking the app during a save or delete no longer cancels it. The write is allowed to finish before the lock clears the keys, so a save the server accepted is no longer reported as failed or lost ([76f953b](https://github.com/hu-ja-ja/kura/commit/76f953b)).
- Card numbers are masked in item details like the security code, password, and other secrets ([#19](https://github.com/hu-ja-ja/kura/pull/19)).

## Changed
- A saved login created by an earlier version is upgraded on the first unlock: Kura asks the server once for the account ID that writes need, then keeps it in the session file.

## [0.1.1](https://github.com/hu-ja-ja/kura/releases/tag/v0.1.1) - 2026-11-23

Maintenance update: dependency and tooling updates only, with no user-facing changes.

### Changed
- Updated the Bitwarden SDK, the URL crate and the bundled development tools.

## [0.1.0](https://github.com/hu-ja-ja/kura/releases/tag/v0.1.0) - 2026-11-06

First release: a native Windows Bitwarden client.

### Added
- Sign in with master password, TOTP and email two-factor; saved login unlock
- Vault list, search, folders, favorites, details and copy
- Tray, auto-lock, autostart and screen capture protection
- Signed updates from inside the app
