# CM 01/02 Save Editor

A Windows x64 save editor for Championship Manager 01/02. Version 5.1 expands the competition editing preview with UEFA Cup registration repairs, Argentine group swaps and final English top-flight standings.

**[Download the latest Windows x64 installer](https://github.com/leandrolsouza/cm0102-save-editor/releases/latest)** · [Release notes](CHANGELOG.md) · [Save compatibility](docs/compatibility.md)

Developed by Leandro Souza. [LinkedIn](https://www.linkedin.com/in/leandrolsouza/)

![Home in version 4.1.0 showing Cruzeiro's club shortcuts, grouped Quick edits and the selected action](docs/screenshots/home-v4.1.0.png)

## Getting started

1. Install the editor on Windows 10 or 11 x64 and open an uncompressed `.sav` file.
2. Search for a player or club in the header, or use **My club**, **Squad** or **Finances** on **Home** for your managed club. Use **Staff** to find staff by name, role, club or employment status.
3. Stage edits and open **Review changes** to check the saved and proposed values or undo an edit. Select **Export copy** to write a new save. The original stays read-only.

Use **Settings** to change the display currency, game folder or language. The editor supports British English and Brazilian Portuguese and keeps your draft when you switch languages. Use **About** to check the installed version and download signed updates.

In **Settings → Appearance**, choose a light or dark theme, compact or comfortable spacing and a text size of 14, 15 or 16 px. Changes apply immediately and are saved locally. **Reset appearance** restores the dark theme, compact spacing and 14 px text while keeping your other preferences. The editor remembers its window size, position and maximised state.

## Screenshots

### Senior national teams

Use **Take charge of a national team** on **Home** to stage an offer while keeping your club job. For eligible replacements on supported Restructures saves, one export records the departure and prepares the offer. Advance in CM and accept the offer in the news. [National team validation](docs/release-validation.md#substituição-do-treinador-da-seleção)

![Senior national team picker showing a vacancy for Brazil](docs/screenshots/national-team-offer.png)

### Save integrity

Open **Save integrity** to check player preference links. Search by player, club or person ID. A missing record can be normal. In supported Restructures 26/27 V1.1 saves, choose **Add preferences** to give one player a first preference, or **Repair in bulk** to create empty records for all eligible players across the save, including those outside the current search. The batch skips ambiguous profiles and individual creations already staged.

Review the count before exporting a new copy. You can undo the whole batch without losing individual edits. [Compatibility and in-game tests](docs/compatibility.md#player-preference-records-in-530)

### Player search and transformations

Use **Advanced filters** in **Players** to combine general, contract, reputation and attribute criteria. Sort the results by age or classic CM Scout rating. On a player profile, open **Quick actions** to transform the player, copy attributes or sign them for your club. The signing preview uses the next career day, a five-year contract, the asking price and the current weekly wage. You can edit the terms before staging. The **Contract** tab supports editing or cancelling eligible agreed transfers.

In **Players → Advanced filters**, tick any number of positions and sides. For example, selecting Defender and Midfielder with Left and Right finds defenders or midfielders who play on either flank. Leave a group empty to allow all options. Type a country name under **Nationality** and choose a suggestion with the mouse or arrow keys and Enter.

**Future and satisfaction (development preview)**. Open **Future and preferences** to remove individual concerns or select them all. Choose a teammate as a favourite, disliked or neutral using the existing preference lists. CM chooses the displayed opinion and may recalculate concerns. **Squad diagnostics → Development** prepares removal of recognised concerns across the squad. Review or undo each change before exporting a new file. In-game persistence is unverified.

**Retirement editing (development preview)**. Use the retirement filter in **Players** to find forecasts and announcements. In **Identity**, set a future date, postpone by one to three seasons from the original date, cancel the retirement or restore the original entry. In **Squad diagnostics → Development**, postpone retirements across all pages. Existing retirement edits are preserved. Review and undo each player separately. This feature requires a recognised retirement record. The game may reschedule a retirement. In-game persistence is still under test.

In **Transform player**, choose **World-class star**, **Wonderkid** or **CM legend**. Each legend has a profile from a CM 3.9.68 career and a simulated peak with current ability set to that career’s potential. Review the proposed ratings, including decreases. For Chiotis and Frey, select **Positions** to turn an outfield player into a goalkeeper. You can undo the entire transformation in Review.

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

### Squad depth

Choose **Squad depth** for the first human-managed club and switch between 4-4-2 and 4-3-3. Coverage counts 11 starter and 11 backup slots. A position counts once as short even if both groups have vacancies. Select a gap to search Recruitment by position and side, or a name to inspect the player. Searches from Squad depth use the same 15/20 threshold for the role and, where applicable, the side. A player can fit a slot even if the CM badge lists a different role. Clear **Fit for** to search by CM description. Changing position or side also returns to the description filter.

Average age covers the squad. Mean CA covers the players assigned to each group. Both use known values and include pending edits. Switch to available players to exclude injuries, active suspensions and players whose eligibility cannot be verified. Third choices can cover more than one position and do not count toward the 22 slots.

Use the development report to check age distribution and successors. Each eligible youngster can cover one veteran. When a starter aged 32 or older lacks a successor, open a search for prospects aged 21 or under in that position. Reveal PA when you want to compare growth potential. The contracts report estimates weekly payroll and savings, accounts for loan contributions and flags upcoming expiries. For confirmed links between a parent club and its B team, the parent’s payroll includes players on its contracts who play for the B team. Their squad appears below their names. The report lists each release condition, marks triggered clauses and reports gaps in wage or expiry data. Recommendations link to player profiles and prefilled recruitment searches. Each gap can show one internal option from the linked B team or a returning loan. These players must meet the position, side, age and CA filters. They do not fill the gap while away. Recruitment excludes players already contracted to the managed club and players involved in a staged transfer or exchange. Reading these reports leaves the save unchanged.

### Competitions (5.1 preview)

Browse competitions by phase and group. Filter fixtures by the name of either club. Select a pending date in **Review changes** to jump to its new position in the calendar. Review future fixture dates, exchange clubs between supported preseason groups or preview a points deduction in a supported league. Open **Final participants** to replace one or both teams in a future English or European Super Cup final. Restructures 26/27 V1.1 also includes the African, Argentine, Brazilian, French, German, Portuguese and Uruguayan super cups. The final must have a single matching competition record. Change either its participants or its date in one export. Choices come from each original club’s country and division and exclude teams already playing that day.

In the Argentine top division in Restructures 26/27 V1.1, open **Swap clubs between groups** before the first fixture. Select one club from each group of 15. Both phases must have identical groups. Review the swap as one change covering both phases, the overall table and the associated fixtures.

In Restructures 26/27 V1.1, open the Mineiro or Paranaense after both championships finish and before next year’s fixtures are scheduled. Under **Next season’s registrations**, remove clubs from each list and add them to the available places. If a previous participant has no state registration, add the club to either list. Only the 24 previous participants are eligible. Review becomes available when both lists contain 12 clubs and at least one registration has changed. Undoing any entry restores the whole batch. CM may reassign clubs at rollover. Check the new schedules after advancing.

Before the 2001 or 2002 UEFA Cup draw in official 3.9.68, open **Qualification places** to exchange direct and preliminary entry between two clubs from the same country. Expand **Places by country** to compare country quotas and actual registrations. Filter to countries where the numbers differ and check the totals for the displayed rows. Review the new direct entrant before export. Swapping entry rounds keeps each country's total and reserves places for clubs joining from other competitions. For 2002, the editor also excludes clubs missing from the statistics list. The estimate for the qualifying round uses the 2001 draw.

If one registration is missing and the editor can identify the club, select **Restore entry**. Check the club and entry round, export and reopen the copy. Swaps and quota changes become available once the registration lists agree.

Under **Places by country**, you can also move one UEFA Cup quota place from one country to another. The editor keeps the total fixed and limits each country to zero through four places. Undo restores the whole quota batch and leaves club swaps in place. This experimental change only updates the current seeding table. Existing entrants stay unchanged. The edited totals survived the draw in 2001 and 2002. CM recalculates quotas each season.

Open **Standings and points deductions** to compare saved positions with projections. If the saved home or away record differs from the scorelines, the editor names the first affected club and disables points deductions, tiebreaker edits and linked promotion changes. Fixtures remain visible. In supported leagues, reorder the recognised tiebreakers and check which clubs would move. The projection uses points and the criteria shown. A range means the editor cannot resolve a tie. Changing the criteria preserves the stored positions.

After the English top division finishes, open **Final standings** before rollover to compare saved positions with the projection. Deductions and tiebreakers are locked at this stage.

In **Review changes**, select **Impact on standings** to compare the original and proposed projections side by side. This combines all pending deductions, ranking criteria and linked movement rules. Uncheck **Only clubs with changes** to include the full tables. If a tie crosses a cutoff, the table shows every possible outcome under the verified rules.

In the top three English divisions, open **Promotion and relegation** to change direct promotion places in the division below. Review both divisions together. The projection reserves one place for the playoff winner. In official CM 3.9.68 the playoff positions are fixed. During the regular season, simulate changes in Review and undo them before exporting. Only restoring the standard number of direct places can be exported (two in the First and Second Divisions, three in the Third).

After the English playoff finals and before rollover in official CM 3.9.68, open the upper division and select **Extra promotion place**. The editor checks both semifinal results against the finalists. The playoff winner keeps its place. If the highest-ranked playoff entrant lost, the editor can promote that club and relegate one more club from the division above. Review or undo each pair independently. The change lasts one season transition.

| Open | Promote from below | Relegate |
| --- | --- | --- |
| Premier Division | 3rd | 17th |
| First Division | 3rd | 21st |
| Second Division | 4th | 20th |

If the Premier Division already has four relegation flags and only three clubs are coming up, the editor can fill the missing place so the bottom club goes down.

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

Run the desktop regression tests on Windows with WebView2 installed.

```powershell
npm run build:desktop-test
npm run test:desktop
```

The tests run in the Tauri window and exercise the Rust commands with synthetic saves in temporary directories. They supply file picker results and cover squad reports, recruitment filters, cross-competition fixture clashes, calendar navigation from Review, player edits and transformations, field undo, scheduled transfers, transfer budget targets, Restructures EUR detection and conversion, export recovery after a blocked overwrite, and reopening exported copies. Windows CI runs the same tests. See the [release validation matrix](docs/release-validation.md) for the tested scenarios and in-game compatibility results.

The Rust crate also provides a CLI. Use `-` in the `export` command to keep the original current ability (CA) or potential ability (PA).

```powershell
cargo run --manifest-path crates/cm-save/Cargo.toml -- inspect game/Cruzeiro.sav
cargo run --manifest-path crates/cm-save/Cargo.toml -- roster game/Cruzeiro.sav "Cruzeiro Esporte Clube"
cargo run --manifest-path crates/cm-save/Cargo.toml -- export game/Cruzeiro.sav 11491 141 - game/Cruzeiro-editado.sav
```

## Licence

The original editor code and project documentation are available under the [MIT License](LICENSE). Copies or substantial portions must retain the copyright notice crediting Leandro Luiz De Souza and the MIT licence text.

Championship Manager, its assets and databases, game saves and third-party dependencies remain subject to their respective rights and licences.
