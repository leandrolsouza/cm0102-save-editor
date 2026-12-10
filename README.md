# CM 01/02 Save Editor

A Windows x64 save editor for Championship Manager 01/02. Version 4.1 adds senior national team appointments, advanced player search with CM Scout ratings, player transformations and a redesigned Home.

**[Download the latest Windows x64 installer](https://github.com/leandrolsouza/cm0102-save-editor/releases/latest)** · [Release notes](CHANGELOG.md) · [Save compatibility](docs/compatibility.md)

Developed by Leandro Souza. [LinkedIn](https://www.linkedin.com/in/leandrolsouza/)

![Home in version 4.1.0 showing Cruzeiro's club shortcuts, grouped Quick edits and the selected action](docs/screenshots/save-overview.png)

## Getting started

1. Install the editor on Windows 10 or 11 x64 and open an uncompressed `.sav` file.
2. Search for a player or club in the header, or use **My club**, **Squad** or **Finances** on **Home** for your managed club. Use **Staff** to find staff by name, role, club or employment status.
3. Stage edits and open **Review changes** to check the saved and proposed values or undo an edit. Select **Export copy** to write a new save. The original stays read-only.

Use **Settings** to change the display currency, game folder or language. The editor supports British English and Brazilian Portuguese and keeps your draft when you switch languages. Use **About** to check the installed version and download signed updates.

## Screenshots

### Senior national teams

Use **Take charge of a national team** on **Home** to stage an offer while keeping your club job. For eligible replacements on supported Restructures saves, one export records the departure and prepares the offer. Advance in CM and accept the offer in the news. [National team validation](docs/release-validation.md#substituição-do-treinador-da-seleção)

![Senior national team picker showing a vacancy for Brazil](docs/screenshots/national-team-offer.png)

### Player search and transformations

Use **Advanced filters** in **Players** to combine general, contract, reputation and attribute criteria. Sort the results by age or classic CM Scout rating. On a player profile, preview **World-class star** or **Wonderkid** before staging changes. The **Contract** tab supports editing or cancelling eligible agreed transfers.

![Advanced player filters with age, ability and Scout Rating ranges](docs/screenshots/player-filters.png)

![Players sorted by Scout Rating with age, position, current ability and potential](docs/screenshots/player-search.png)

![Kaio Jorge's World-class star preview comparing current and proposed ratings](docs/screenshots/player-transformation.png)

### Staff directory and profiles

Search **Staff** by name, filter by role, club or employment status, and sort by name, role or club. Open a profile to edit supported contract terms, reputation, coaching style and ratings. The **Transfers** tab offers the hires, moves, role changes, releases and appointments available for the selected person and save.

![Staff directory with search, filters and sortable columns](docs/screenshots/staff-directory.jpg)

![Lisca's staff profile showing coaching style, reputation, coaching and scouting ratings](docs/screenshots/staff-profile.jpg)

### Quick edits

- **Maximise attributes** offers attribute groups and positional presets. A preset shows the changes for each player and the position and side ratings behind each suggestion. For wide roles, choose the right side, left side or both before adjusting the selection.
- **Improve staff** previews role-specific coaching, scouting or physiotherapy changes. The default target is 20.
- **Renew player contracts** and **Renew staff contracts** suggest eligible contracts expiring within one in-game year. The default adds three years to the current expiry and keeps the weekly wage. Select who to include after comparing both dates.
- **Wreck rival** previews physical condition, morale and cash changes. Choose up to 11 eligible injury targets, with the opposing club added to each target's disliked clubs. The suggestions use CA, then PA, and include a goalkeeper when eligible. Choose a replacement slot if a target's list is full.

The squad recovery, injury and suspension removal, balance credit and CA/PA tools are also available from **Home**. In **Review changes**, a staged CA edit shows the visible ratings affected. Review supports undoing individual changes and supported batches before exporting.

![Staff renewal preview comparing current and proposed expiry dates and showing unchanged weekly wages](docs/screenshots/staff-contract-renewal.jpg)

![Wreck rival preview showing Atlético Mineiro's balance, condition, morale, and paired injuries and disliked-club changes](docs/screenshots/rival-preview.jpg)

### Club finances

The club profile includes identity, stadium and facilities, finances and board, squad and staff, and competitions and history. In **Finances**, preview the adjustment needed to use a positive cash balance as the transfer budget target. The fields available depend on the save and game version.

![Cruzeiro's Finances and board tab showing balance, wage bill and estimated transfer budget](docs/screenshots/club-finances.jpg)

## Documentation

- [Save compatibility](docs/compatibility.md) covers supported game versions, editing limitations and preview status.
- [Release notes](CHANGELOG.md) list the changes in each version.
- [Roadmap through v7.0.0](ROADMAP.md) covers players, clubs, staff, competitions, batch editing and the club management assistant.
- [Windows distribution](docs/distribution.md) covers updater signing and GitHub Releases.

## Development

The Rust core reads, interprets and writes saves. The desktop app uses Tauri 2 with a TypeScript and CSS frontend. The initial target is Windows 10/11 x64. Game files and development saves stay local and are ignored by Git.

On Windows, install Rust with the MSVC toolchain, Microsoft C++ Build Tools, WebView2 and a Node.js version compatible with Vite 8. CI uses Node.js 22. [Official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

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

## Licence

The original editor code and project documentation are available under the [MIT License](LICENSE). Copies or substantial portions must retain the copyright notice crediting Leandro Luiz De Souza and the MIT licence text.

Championship Manager, its assets and databases, game saves and third-party dependencies remain subject to their respective rights and licences.
