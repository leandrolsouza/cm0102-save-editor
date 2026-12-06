# CM 01/02 Save Editor

A standalone Windows x64 save editor for Championship Manager 01/02 careers. Version 3.0 adds club profile editing, a save overview and squad-wide previews for physical condition and morale. [Save compatibility and validation status](docs/compatibility.md)

Open an uncompressed save and search for a club or player. Depending on the record, you can edit identity, attributes, preferences, squad details, contracts or career history. Review the changes and export a new `.sav` file. The editor opens the original in read-only mode.

Open **Settings** in the footer to change the language, display currency or game folder. You can switch between Brazilian Portuguese and British English with a save open and continue editing the same draft. Find the app version and update controls in **About**.

## Documentation

- [Save compatibility](docs/compatibility.md) covers supported game versions, editing limitations and preview status.
- [Release notes](CHANGELOG.md) list the changes in each version.
- [Roadmap through v6.0.0](ROADMAP.md) covers players, clubs, competitions, batch editing and the club management assistant.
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
