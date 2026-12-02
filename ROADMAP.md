# Roadmap through v6.0.0

Version **1.0.0** introduced current ability (CA) and potential ability (PA) editing and save export. **2.0.0** extends editing across most of the player profile. **3.0.0** extends it to most of the club profile. **4.0.0** adds competitions and career rules. **5.0.0** adds batch editing, save comparison, presets and change history. **6.0.0** adds lineup suggestions and club management tools.

## Public Windows x64 distribution

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| Publishing | GitHub Actions builds the NSIS installer for semantic version tags and publishes it with generated notes, `latest.json` and the signature on GitHub Releases. | Check the tag version, all three assets and anonymous access to the stable manifest. Verify that a preview leaves the stable channel on its current version. |
| Updates | Tauri checks the stable release at startup. The footer signals an update, and **About** lets users check, download and monitor progress. | Install a signed version, detect a newer stable version and download it. Verify restart occurs only after selecting **Restart and install**. Check the new footer version, protection for pending edits and offline save opening. |
| About | Show the Tauri metadata version, description, credits, repository, support and manual update check. | Check that the footer and About show the same version. Open both destinations in the browser and verify the manual check messages. |

[Publishing procedure](docs/distribution.md) · [Distribution validation (Portuguese)](docs/release-validation.md#distribuição-pública)

## v2.0.0 — Player editing

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha 1 — Identity** | Edit first name, surname, common name, birth date, nationalities and international eligibility. Edit birthplace in formats that store the player's hometown. | Test accented names, dates and available country and city references. Record birthplace coverage in the compatibility matrix. Verify that a name edit affects only the selected player, including when players shared the original name-table entry. |
| **Alpha 2 — Ability and profile** | Edit CA, PA, technical, mental, physical and goalkeeping attributes, positions, sides, preferred foot and ability with each foot. Include hidden personality attributes, consistency, important matches, injury proneness and national and international reputation. | Compare the profile with CM. Test limits, special values and ambiguous records. Verify how stored values map to the game's display scale. |
| **Alpha 3 — Preferences** | Edit four lists covering liked and disliked players and staff, and liked and disliked clubs. Search for and replace a link, remove an entry or clear a list. Add shortcuts for the current manager or club. | Verify capacity and references for each list. Test every category, empty slots, individual removal and clearing while preserving the other preferences. Open the copy in CM and check the links after advancing and re-saving. |
| **Beta 1 — Condition and squad** | Edit morale, condition, match fitness, injuries, suspensions, shirt number, squad status and transfer or loan availability. | Check the player profile and squad. Advance until an injury ends and a suspension is served, then verify dates, counters and affected references. |
| **Beta 2 — Contracts and moves** | Edit contract type, dates, wages, squad role, bonuses and clauses. Support transfers, loans, recalls and releases to free agency. | Open each exported copy in CM and check the player profile, squads, contract and affected registrations. Verify that the player appears only in the expected squads, retains the parent club during a loan and has the correct contract at every step. |
| **Beta 3 — History and international duty** | Edit career records by season, club and competition, including appearances, goals, assists and cards. Support call-ups, caps and international goals where the validated format stores them. | Check that the game profile and totals reflect the edits. Advance and re-save the career to check for duplicated counts and inconsistent references. |
| **Release — Profile and review** | Organise the profile into **Identity**, **Attributes**, **Preferences**, **Squad and condition**, **Contract** and **History**, with field-level errors. Review old and new values by player, undo a pending field edit and export edits to multiple players in one copy. | Maintain a field matrix by save version and test each group in the original CM 3.9.68. Verify advertised fields in patches. Load, advance and re-save the copy in CM, confirm the edits and check that unrelated data was preserved. |

Version 2.0 edits existing player records. Creating and deleting players is deferred to future milestones. Player moves update the relevant player, club, contract and registration records together. [Player compatibility](docs/compatibility.md#player-editing-in-200) · [Implementation and validation history (Portuguese)](docs/roadmap-history.md#v200--edição-de-jogadores)

## Before v3.0.0 — Player editing workflow

| Deliverable | Acceptance criteria |
| --- | --- |
| Profile sections, compact attribute tables and navigation between players in a squad or search result. Stage edits on the profile and review them grouped by player. | At 1024 × 768, verify that technical attributes use two columns and edit CA, two attributes and the wage. In a narrow window, check that tables stack in tab order. Switch sections with edits in progress, correct an invalid value with focus on the field, move to the next player by keyboard and review both together. Return from the profile and check that the filter, page and selected player were preserved. |
| Up to five recent saves on the home screen. | Open two saves and restart the editor. Reopen one from the list, verify its order and check for duplicates. Check the guidance for a missing file. Remove an entry, restart and confirm that the entry disappears and the file is still available through the picker. |
| Edit and cancel agreed transfers in **Contract**. | Review old and new values, undo before exporting and read back the copy to confirm the current contract and other deals were preserved. Advance an edited deal and a cancelled deal in CM and check both outcomes. |
| Edit the club's asking price in **Squad and condition**. | Stage the price, review the old and new values, undo the field individually and reopen the export. Verify the value in CM and advance the calendar. |
| Add and remove injuries and suspensions in **Squad and condition**. | Search for and select an injury type. In one copy, add and remove each kind of record, review and test individual undo. Reopen the copy and check the affected profiles. Verify the records in CM, advance until the new ones expire or are served, and check the histories. |
| Set monthly instalments, sell-on percentages and payments tied to league appearances and caps. | Schedule a transfer with all four terms, review and reopen the copy, then edit each term individually. Advance until the deal completes in CM and verify the first instalment and all three clauses in the re-saved career. |
| Include a player from the buying club in a new transfer deal. | Search the buyer's squad, enter the included player's contract, review both players and export. Advance and re-save in CM, then check the fee, club changes and both contracts. |
| Edit and cancel agreed player exchanges in **Contract**. | Change the date, fee, clauses and both new contracts. Review the edit and cancellation, then reopen the two copies. Advance both to verify that the edited deal moves both players and the cancelled deal keeps both at their current clubs. |
| Sign a free agent or agree a pre-contract for arrival after the current deal ends. | Choose the action that matches the player's status. Review club, wage, expiry and calculated arrival date in one export, then reopen the copy and check both offers. In CM, advance through the signing date and the current contract's expiry, re-save and check both squads and contracts. |
| Copy attributes between players in the same career. | Find the source, select groups and deselect individual fields. Compare the preview with the staged profile, including cases where the destination uses a different scale. Verify that the review lists changes only for the destination player. |

## v3.0.0 — Club editing

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha 1 — Identity and links** | Open a profile from club search. Edit full and short names, nickname, founding year, location, reputation, colours and kits. Search for, add, replace or remove rivals, affiliates and other relationships stored in the save. | Check accented names, location references and visual identity in CM. Check both clubs after a rivalry edit and verify whether the save requires updating both directions. |
| **Alpha 2 — Stadium, facilities and supporters** | Edit main and alternative stadium links, capacities, seating, pitch dimensions and expansion limits. Include training and youth facilities, attendance and match or season ticket prices when stored in the save. | Test a stadium move and a shared stadium edit. Check the affected clubs, capacity consistency, and the venue and attendance of a home match. |
| **Beta 1 — Finances and board** | Edit balance, transfer and wage budgets, recorded income and expenses, debt, sponsorship, financial status and board targets. Show currency, units and reporting periods where applicable. | Compare with the CM finance screen. Test negative balances and due dates, advance to a finance update and check the recalculated totals against the edits. |
| **Beta 2 — Squad, youth and staff** | Move players among the first, reserve and youth teams. Include managers, staff, roles and contracts where stored. Open the v2.0 transfer, loan and release actions from the club squad. | Check squads, contracts, roles and registrations after reopening the copy. Test an internal reassignment, a move between clubs and a manager swap with updated staff records. |
| **Beta 3 — Competitions and history** | Edit links to existing competitions and divisions, seasons, placings, titles, records and club statistics. Support division changes after mapping entries, fixtures, promotion and relegation rules. | Check history and totals in CM. For division changes, verify entrants, fixture generation and season rollover. |
| **Release — Profile and combined review** | Organise the profile into **Identity and links**, **Stadium and facilities**, **Finances and board**, **Squad and staff** and **Competitions and history**. Review old and new values, undo individual edits and export club and player changes in one copy. | Maintain a field matrix by save version. Edit a club and player in the same copy, open it in CM and advance. Re-save and read back the edited records to verify that unrelated data was preserved. |

Version 3.0 edits existing clubs. Creating, merging and deleting clubs is deferred to future milestones. The compatibility matrix records which fields can be edited or viewed. For shared stadiums, relationships, contracts and registrations, the review lists affected records before export. [Club editing compatibility](docs/compatibility.md#club-editing-in-30-preview) · [Technical history (Portuguese)](docs/roadmap-history.md#v300--edição-de-clubes)

### Previews and goals for the stable 3.0 release

The current preview is `3.0.0-beta.12`. Restructures re-saved the Argentine swap after the opening rounds and the season rollover. The Windows x64 package was checked locally. [Beta.12 package validation (Portuguese)](docs/release-validation.md#v300-beta12)

Each beta focuses on one deliverable. Record the evidence for each goal in the compatibility matrix. For write validation, open the copy in CM, advance and re-save to a new file. Read back the change and verify the source save's hash. For format investigations, record the versions, blocks and samples covered and leave inconclusive fields open. [Detailed v3.0 matrix (Portuguese)](docs/release-validation.md#matriz-de-compatibilidade-da-v30)

| Version | Deliverable | Completion criteria |
| --- | --- | --- |
| **3.0.0-beta.11** | Validate Uruguayan division swaps | **Complete.** CM re-saved Torque–Plaza Colonia and Torque–Cerro after both clubs in each pair played in their new divisions. The Torque–Cerro export preserved 18 existing statistics rows. Entries and results were checked, and Torque–Fénix passed the season rollover. [Uruguayan evidence (Portuguese)](docs/release-validation.md#cópias-experimentais-da-troca-uruguaia) |
| **3.0.0-beta.12** | Validate the Argentine division swap | **1. Complete.** CM re-saved Boca Juniors–Acassuso after both clubs played in their new divisions. Group assignments, fixtures and standings were checked. **2. Complete.** The 2028 re-save confirmed the entrants, new fixtures, archived 2027 results and both clubs' previous divisions and finishes. [Opening rounds (Portuguese)](docs/release-validation.md#cópia-experimental-da-troca-argentina) · [Rollover (Portuguese)](docs/release-validation.md#virada-da-temporada-argentina) |
| **3.0.0-beta.13** | Validate the Portuguese division swap | Re-save Vizela–Belenenses after both clubs play in their new divisions and check the single table and groups. Re-save after rollover and check entrants, fixtures and the previous season record. [Portuguese evidence (Portuguese)](docs/release-validation.md#troca-entre-liga-portugal-2-e-liga-3) |
| **3.0.0-beta.14** | Complete identity and stadium coverage | Investigate nickname, founding year, affiliations and pitch dimensions, with one goal per pending field. Where editing is supported, verify a re-save in CM. [Identity and stadium matrix (Portuguese)](docs/release-validation.md#matriz-de-compatibilidade-da-v30) |
| **3.0.0-beta.15** | Complete finances, youth and staff coverage | Cover budgets, debt due dates, sponsorship contracts and remaining youth and staff operations, with one goal per pending field or operation. Record the mapping and verify a re-save in CM for editable records. [Finances, youth and staff matrix (Portuguese)](docs/release-validation.md#finanças-e-diretoria) |
| **3.0.0-rc.1** | Prepare the stable release | Review the matrix and resolve open scope and compatibility items. Build the candidate installer and record its hash. Test clean installation, update and removal on a clean Windows setup, including save opening and preservation. [Release acceptance checklist (Portuguese)](docs/release-validation.md#aceite-do-lançamento-da-v30) |

## v4.0.0 — Competitions and career rules

The **Competitions** screen will edit existing leagues and cups directly and allow review of affected clubs, phases and matches.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Entrants and groups** | Browse leagues, cups, phases and groups. Add, remove or replace entrants and move clubs between groups in supported phases. | Open the copy in CM and check entries, groups and affected clubs. Test duplicates, available places and conflicts with played matches. |
| **Beta — Fixtures and standings** | Reschedule future matches and add or remove points deductions, with a review of the impact on the table. | Verify that CM plays the match on the new date, updates the table with the deduction and preserves played results. Check fixture clashes for both clubs. |
| **Release — Season rules** | Edit ranking criteria, qualifying places, promotion and relegation rules where the save fields have been confirmed. Show expected effects before export. | Open the copy in CM, play a round and complete the season. Check that the next season has the expected entrants, places and fixtures. Re-save in CM and verify the records. |

The compatibility matrix will identify which rules live in the save and which depend on the executable. Tests must include at least one league and one cup in the original 3.9.68, plus competitions advertised as supported in patches. Compressed save support can ship independently of v4.0.

## v5.0.0 — Batch editing and save comparison

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Batch editing** | Filter players, clubs and competitions, select records and stage an edit for the group. Preview previous and proposed values for each record and allow item removal before confirmation. | Apply changes to players and clubs in one session. Test an empty selection, exclusions in the preview and unsupported fields. Confirm that only approved entries reach the review. |
| **Beta — Save comparison** | Open two copies of the same career in read-only mode. Show changed fields and records present in only one copy. Stage selected differences when the record match and links can be confirmed. | Compare copies with known player, club and competition changes. Show ambiguous matches and verify they are view-only. |
| **Release — Presets and history** | Save, edit and reuse sets of filters and operations. Preview each run. Record the execution, affected records, old and new values and exported copy. Undo an entire batch or remove individual pending changes before export. | Reuse a preset in another supported career, test the preview with unavailable fields and verify that the history matches the actions taken. Test overlapping batches and confirm that undoing one preserves the other edits. |

For release testing, apply batches to players and clubs, undo some changes and export a copy. Compare exported fields with the final review, verify the original hash and load the copy in CM. Advance the career, re-save in CM and confirm that the approved edits persisted. Compressed save support remains a separate deliverable.

## v6.0.0 — Squad and club management assistant

The assistant uses the human-controlled club's active tactic to suggest decisions for the next match and support squad planning.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Suggested lineup and bench** | Read the active tactic and suggest starters and substitutes by formation slot, taking position, side, relevant attributes, condition and availability into account. Explain selections, show alternatives and let users lock their own choices before recalculating. Offer best available XI, rotation and youth development modes. | Compare the formation with CM. Test injuries, suspensions, eligibility, an incomplete bench and players who cover several positions. Check that suggestions respect locked choices, list each player once and flag slots without an eligible player. |
| **Beta — Depth chart** | Show potential starters and backups by formation slot. Flag players used out of position and positions with limited cover. Open a player profile or recruitment search from a slot. | Change the active tactic between two saves of the same career and verify that slots and coverage follow the formation. Test positions with no backup and players who cover several slots to identify when one absence leaves multiple gaps. |
| **Release — Management hub** | Combine lineup, depth chart, upcoming fixtures, availability and rest alerts, expiring contracts, loan returns and recruitment priorities. Link alerts to the relevant profile, squad or search. | Compare dates and alerts with the save and CM. Advance and reopen the career to verify that the next match, unavailable players and deadlines update. Check that shortcuts open the correct profile or search. |

If the active tactic is unavailable, users can choose a formation for analysis. Missing data, such as eligibility or availability, is shown as unknown. Writing lineups to a save is deferred until starter and bench changes have been validated and the export opens in CM.

## Acceptance criteria for v2.0 through v6.0

- Before enabling a field, document its block, position, representation, bounds and references. Start with the original CM 3.9.68 and record coverage for each tested patch, including the Cruzeiro sample.
- Validate fields and links in the Rust core. Keep the review and **Export copy** flow in Tauri, open the source in read-only mode and prevent overwriting existing files.
- Use synthetic samples to test bounds and byte preservation. When an edit updates references, check the affected records too. Test the workflow on Windows, then read back saves advanced and re-saved in CM.
- Keep compressed save detection and guidance. Include search, squad navigation and CA and PA editing in regression checks.
- On Windows, test the integrated title bar. Drag, resize, minimise, maximise, restore and close the window. Open a save using the header button and verify navigation to **Clubs**.

## Milestones through v1.0.0

[Initial release compatibility](docs/compatibility.md#initial-release)

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **v0.1.0 — Container reader** | Rust crate and inspection CLI. Read the header, index blocks, detect compression and read by offset. | List the 158 entries in the local save, locate `club.dat` and reject synthetic samples with truncated headers or out-of-bounds entries. |
| **v0.2.0 — Clubs and players** | Decode clubs, names, people and players. Join IDs to retrieve squads, CA and PA. | Compare the Cruzeiro squad and a sample of players with an independent reference. Check accented names and handle missing references. |
| **v0.3.0 — Desktop browsing** | Open files with the native Tauri picker, search clubs and players, and navigate between squads and profiles. | Open the local save in the app, find Cruzeiro and open a profile. Show loading, empty search and read error states. |
| **v0.4.0 — First edit** | Edit CA and PA, review old and new values, discard pending edits and export a copy. | Verify that the source hash stays the same, the editor reopens the export and CM loads it and advances at least one day. Independently read back the exported values. |
| **v0.9.0 — Release candidate** | Test the save matrix, add actionable errors and prepare a Windows x64 installer. | Test truncated, compressed and incompatible files, plus an export failure. Install and exercise the full flow on the validation Windows machine. |
| **v1.0.0 — Initial release** | Distribute an installer with release notes and validated compatibility. | Confirm the full workflow from opening to a verified edit on at least one uncompressed save from the original 3.9.68. Record results for patched saves, including the Cruzeiro sample after identifying its setup. |

### v1.0.0 scope

- The first release edits CA and PA. The core validates values against the confirmed save representation and preserves other fields.
- The editor detects compression and guides users to save an uncompressed copy in CM. Reading and writing compressed saves is deferred.
- Transfers, contracts, finances, tactics, batch editing and live memory editing are deferred.
- The initial interface is in Brazilian Portuguese, and the release target is Windows x64.

### Initial validation matrix

| Sample | Verification |
| --- | --- |
| Local Cruzeiro save | Index, club and squad decoding, accented names, export and loading in the original environment. |
| Uncompressed save from the original 3.9.68 | Read and write in a known installation, including advancing the career. |
| Compressed save made by CM | Detection and app guidance. |
| Synthetic samples | Truncation, bounds, missing links and preservation of unrelated fields. |

For each real save tested, record the known executable version, patch and database, and the results for reading, writing and loading in CM.

## Editor localisation

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Stage 1 — Main workflow in Portuguese and English** | Typed catalogues for Brazilian Portuguese and British English. The footer language selector remembers the choice. On first use, prefer a supported system language and fall back to Brazilian Portuguese. Localise opening and recent saves, navigation, search, review and export, including their dialogs, accessible labels and file errors. | In Tauri, open a save, stage an edit, switch languages with the career still open and export a copy. Check that search filters, profile drafts and staged edits survive the switch, and that the choice persists on restart. Check invalid saves and existing export destinations. |
| **Stage 2 — Profiles and remaining text** | Localise player and club profiles, review fields and values, About, update messages and Rust diagnostics. Use stable identifiers for player attributes, groups, international squads and updater errors. | Switch languages with an unsubmitted profile edit and again from Review. Check the field labels, values and diagnostics in both languages. Use a signed local feed to download, install and reopen the updated app in each language. Check catalogue keys, diagnostic coverage and interpolation parameters. Keep the names stored in the save and format its values for the selected language. |
