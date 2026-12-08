# CM 01/02 Save Editor

A Windows x64 save editor for Championship Manager 01/02. Edit player, club and staff profiles, apply quick edits to a squad, and export a separate copy of your career.

**[Download the latest Windows x64 installer](https://github.com/leandrolsouza/cm0102-save-editor/releases/latest)** · [Release notes](CHANGELOG.md) · [Save compatibility](docs/compatibility.md)

![Home showing the Cruzeiro club shortcuts and eight quick edits, with player and club search in the header](docs/screenshots/save-overview.png)

## Getting started

1. Install the editor on Windows 10 or 11 x64 and open an uncompressed `.sav` file.
2. Search for a player or club in the header, or use **My club**, **Squad** or **Finances** on **Home** for your managed club. Use **Staff** to find staff by name, role, club or employment status.
3. Stage edits and open **Review changes** to check the saved and proposed values or undo an edit. Select **Export copy** to write a new save. The original stays read-only.

Use **Settings** to change the display currency, game folder or language. The editor supports British English and Brazilian Portuguese and keeps your draft when you switch languages. Use **About** to check the installed version and download signed updates.

## Screenshots

### Quick squad edits

Use **Quick edits** on Home to restore condition or morale, recover the squad, heal injuries, clear suspensions, add club funds, raise CA and PA, or maximise attribute groups. Ability and attribute edits have an optional player picker. **Stage changes** opens **Review changes**, where you can check each affected record and undo edits before exporting.

### Club finances

The club profile includes identity, stadium and facilities, finances and board, squad and staff, and competitions and history. The fields available depend on the save and game version.

![Arsenal's finances and board section showing balance, wage bill and estimated transfer budget](docs/screenshots/club-finances.jpg)

## Documentation

- [Save compatibility](docs/compatibility.md) covers supported game versions, editing limitations and preview status.
- [Release notes](CHANGELOG.md) list the changes in each version.
- [Roadmap through v7.0.0](ROADMAP.md) covers players, clubs, staff, competitions, batch editing and the club management assistant.
- [Windows distribution](docs/distribution.md) covers updater signing and GitHub Releases.

## Development

The Rust core reads, interprets and writes saves. The desktop app uses Tauri 2 with a TypeScript and CSS frontend. The initial target is Windows 10/11 x64. Game files and development saves stay local and are ignored by Git.

On Windows, install Rust with the MSVC toolchain, Microsoft C++ Build Tools, WebView2 and a Node.js version compatible with Vite 7. [Official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

```powershell
npm ci
npm run tauri -- dev
```

Run these commands from the repository root to check the code and build the NSIS installer.

```powershell
cargo test --manifest-path crates/cm-save/Cargo.toml
npm run check
npm run tauri -- build
```

The installer is generated in `src-tauri/target/release/bundle/nsis/`.

The Rust crate also provides a CLI. Use `-` in the `export` command to keep the original current ability (CA) or potential ability (PA).

```powershell
cargo run --manifest-path crates/cm-save/Cargo.toml -- inspect game/Cruzeiro.sav
cargo run --manifest-path crates/cm-save/Cargo.toml -- roster game/Cruzeiro.sav "Cruzeiro Esporte Clube"
cargo run --manifest-path crates/cm-save/Cargo.toml -- export game/Cruzeiro.sav 11491 141 - game/Cruzeiro-editado.sav
```
