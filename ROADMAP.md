# Roadmap through v7.0.0

Version **1.0.0** introduced current ability (CA) and potential ability (PA) editing and save export. **2.0.0** extends editing across most of the player profile. **3.0.0** extends it to most of the club profile. **4.0.0** adds dedicated staff editing. **5.0.0** adds competitions and career rules. **6.0.0** adds batch editing, save comparison, presets and change history. **7.0.0** adds lineup suggestions and club management tools.

## Public Windows x64 distribution

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| Publishing | GitHub Actions builds the NSIS installer for semantic version tags and publishes it with generated notes, `latest.json` and the signature on GitHub Releases. Published betas are normal releases and keep their version suffix. | Check the tag version, all three assets and anonymous access to the manifest from the release marked **Latest**. Verify that the manifest reports the published version, including its suffix. |
| Updates | Tauri checks the GitHub release marked **Latest** at startup. The footer signals an update, and **About** lets users check, download and monitor progress. | Install a signed version, detect and download a newer published version. Verify restart occurs only after selecting **Restart and install**. Check the new version in About, protection for pending edits and offline save opening. |
| About | Show the Tauri metadata version, description, credits, repository, support and manual update check. | Check that About shows the version from the Tauri metadata. Open both destinations in the browser and verify the manual check messages. |

[Publishing procedure](docs/distribution.md) · [Distribution validation (Portuguese)](docs/release-validation.md#distribuição-pública)

## v2.0.0 — Player editing

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha 1 — Identity** | Edit first name, surname, common name, birth date, nationalities and international eligibility. Edit birthplace in formats that store the player's hometown. | Test accented names, dates and available country and city references. Record birthplace coverage in the compatibility matrix. Verify that a name edit affects only the selected player, including when players shared the original name-table entry. |
| **Alpha 2 — Ability and profile** | Edit CA, PA, technical, mental, physical and goalkeeping attributes, positions, sides, preferred foot and ability with each foot. Include hidden personality attributes, consistency, important matches, injury proneness and national and international reputation. | Compare the profile with CM. Test limits, special values and ambiguous records. Verify how stored values map to the game's display scale. |
| **Alpha 3 — Preferences** | Edit four lists covering liked and disliked players and staff, and liked and disliked clubs. Search for and replace a link, remove an entry or clear a list. Add shortcuts for the current manager or club. | Verify capacity and references for each list. Test every category, empty slots, individual removal and clearing while preserving the other preferences. Open the copy in CM and check the links after advancing and re-saving. |
| **Beta 1 — Finances and board** | Edit the balance, transfer budget adjustment, supported wage inputs, recorded income and expenses, immediate investment credits, financial status, board roles and targets. Show the current budget estimate, wage bill and saved financial notices. | Compare the budget estimate with CM, including a negative balance. Verify currency changes preserve staged edits. Export and read back the stored amounts and board edits, then advance through a financial update and verify the edited inputs and recalculated totals. |
| **Beta 2 — Contracts and moves** | Edit contract type, dates, wages, squad role, bonuses and clauses. Support transfers, loans, recalls and releases to free agency. | Open each exported copy in CM and check the player profile, squads, contract and affected registrations. Verify that the player appears only in the expected squads, retains the parent club during a loan and has the correct contract at every step. |
| **Beta 3 — History and international duty** | Edit career records by season, club and competition, including appearances, goals, assists and cards. Support call-ups, caps and international goals where the validated format stores them. | Check that the game profile and totals reflect the edits. Advance and re-save the career to check for duplicated counts and inconsistent references. |
| **Release — Profile and review** | Organise the profile into **Identity**, **Attributes**, **Preferences**, **Squad and condition**, **Contract** and **History**, with field-level errors. Review old and new values by player, undo a pending field edit and export edits to multiple players in one copy. | Maintain a field matrix by save version and test each group in the original CM 3.9.68. Verify advertised fields in patches. Load, advance and re-save the copy in CM, confirm the edits and check that unrelated data was preserved. |

Version 2.0 edits existing player records. Creating and deleting players is deferred to future milestones. Player moves update the relevant player, club, contract and registration records together. [Player compatibility](docs/compatibility.md#player-editing-in-200) · [Implementation and validation history (Portuguese)](docs/roadmap-history.md#v200--edição-de-jogadores)

## Before v3.0.0 — Player editing workflow

| Deliverable | Acceptance criteria |
| --- | --- |
| Profile sections, compact attribute tables and navigation between players in a squad or search result. Stage edits on the profile and review them grouped by player. | At 1024 × 768, verify that technical attributes use two columns and edit CA, two attributes and the wage. In a narrow window, check that tables stack in tab order. Switch sections with edits in progress, correct an invalid value with focus on the field, move to the next player by keyboard and review both together. Return from the profile and check that the filter, page and selected player were preserved. |
| One primary action on the home screen and up to five recent saves with distinguishable folder names. | At 1024 × 768 in Tauri, open two saves with the same name from different folders and restart the editor. Use the keyboard to distinguish their paths and reopen each one. Check the list order, visible focus and guidance for a missing file. Remove and undo an entry using the keyboard, then remove it again and verify after restart that the file is still available through the picker. |
| Open each save on Home with profile, squad, finance and quick edit shortcuts for the identified human-managed club. Provide global player and club search in the save header and show the pending count in the Review navigation. Stage minimum physical condition and morale for the first team, reserves or the entire squad and open Review. | Open a save in Tauri and check the filename, career date and managed club. Check that club shortcuts and quick edits require exactly one identified human-managed club. Open a player through keyboard search and use the header search from a profile and in a narrow window. Stage both fields, verify in Review that values at or above the minimum stay unchanged, undo one batch and export the other. Reread the copy and verify that the original and unrelated fields were preserved. |
| Group language, display currency and the game folder under **Settings**. Show the number of staged review rows in the sidebar, mark drafts on profiles and explain that export creates a separate file. | At 1024 × 768 in Tauri, open a save and change the settings with a draft. Stage one club field and one player field, verify the sidebar count, switch languages from Review and check that both rows remain. Undo one field and export the other. Confirm the count clears after export and the source file hash is unchanged. |
| Load the club-name catalogue and B-team links from the configured game folder or detect a compatible installation in the save's folder hierarchy. Offer manual selection when loading fails and remember a validated choice in **Settings**. | Open a Restructures save under its installation with the folder unset and verify that the first relevant profile resolves the catalogue without showing a picker. Open a copy outside the installation, check that an invalid selection leaves Settings unchanged, then select the matching installation and reopen the copy to verify the saved preference. Repeat with an incompatible configured folder to verify manual recovery. |
| Use day/month/year consistently for dates of birth and preserve navigation context between profiles and Review. | At 1024 × 768 in Tauri, compare an ambiguous date in the field, saved value and Review in both languages. Reject an impossible date and a date after the career date. Scroll in a club section and open another section at the top. Open an edited club field and the birth date from Review and verify that returning restores focus to each source row. |
| Keep the header and edit actions visible while club and player profile fields scroll. | At 1024 × 768 in Tauri with a save open, scroll a long section of each profile to the end. Check that the actions stay in place, then stage an edit, visit Review and reopen the edited field. |
| Standardise profile actions and edit indicators. Add a country filter to Clubs and a club filter and CA/PA ordering to Players. | At 1024 × 768 in Tauri, combine name search with each filter, clear the filters and verify that the result starts on page one. Check CA and PA order across page boundaries, including a staged ability. Stage a field on each profile and check the action order, saved value and section count. |
| Make the Clubs country filter searchable and display known country names in the editor language. | Open a save with Portuguese country names in English. Find a country by its English name and its Portuguese spelling, select it with the keyboard and switch languages. Verify that the displayed name changes and the same filter remains active. |
| Keep review column headers and export visible. Show session and group counts, support review search and collapsible groups, and confirm before discarding all staged changes. | At 1024 × 768 in Tauri, review a long list of club and player changes. Scroll to the last group, search by name and field, collapse and expand the results, and return from a profile to the same row. Cancel and confirm the discard dialog. Export with a search active and verify that a change outside the search reached the copy and the source hash stayed the same. |
| Add **Open copy** and **Show in folder** to the export confirmation. | At 1024 × 768 in Tauri on Windows, export a save to a new file. Verify that File Explorer selects the exported file and that opening the copy loads it as the active save directly, with the exported edits. |
| Show operation errors in a persistent top-right toast with a recovery action. Show export success in a timed toast and confirm discard in a modal. | At 1024 × 768 in Tauri, try exporting to an existing path. Check that the toast offers another name and preserves the existing file and staged changes. Export to a new path, check that the success toast expires and cancel a discard confirmation to preserve the staged changes. |
| Edit and cancel agreed transfers in **Contract**. | Review old and new values, undo before exporting and read back the copy to confirm the current contract and other deals were preserved. Advance an edited deal and a cancelled deal in CM and check both outcomes. |
| Edit the club's asking price in **Squad and condition**. | Stage the price, review the old and new values, undo the field individually and reopen the export. Verify the value in CM and advance the calendar. |
| Add and remove injuries and suspensions in **Squad and condition**. | Search for and select an injury type. In one copy, add and remove each kind of record, review and test individual undo. Reopen the copy and check the affected profiles. Verify the records in CM, advance until the new ones expire or are served, and check the histories. |
| Set monthly instalments, sell-on percentages and payments tied to league appearances and caps. | Schedule a transfer with all four terms, review and reopen the copy, then edit each term individually. Advance until the deal completes in CM and verify the first instalment and all three clauses in the re-saved career. |
| Include a player from the buying club in a new transfer deal. | Search the buyer's squad, enter the included player's contract, review both players and export. Advance and re-save in CM, then check the fee, club changes and both contracts. |
| Edit and cancel agreed player exchanges in **Contract**. | Change the date, fee, clauses and both new contracts. Review the edit and cancellation, then reopen the two copies. The original 3.9.68 and the Restructures 26/27 V1.1 academy test installation re-saved both outcomes after the scheduled date. The edits moved both players on the new terms, and the cancellations preserved the original squads and contracts. [Exchange evidence (Portuguese)](docs/save-format.md#troca-de-jogadores) |
| Sign a free agent or agree a pre-contract for arrival after the current deal ends. | Choose the action that matches the player's status. Review club, wage, expiry and calculated arrival date in one export, then reopen the copy and check both offers. The original 3.9.68 and the Restructures 26/27 V1.1 academy test installation re-saved both signings with the expected squads, wages and contract dates. [Signing evidence (Portuguese)](docs/save-format.md#contratação-sem-clube-e-pré-contrato) |
| Copy attributes between players in the same career. | Find the source, select groups and deselect individual fields. Compare the preview with the staged profile, including cases where the destination uses a different scale. Verify that the review lists changes only for the destination player. |

## v3.0.0 — Club editing

The 3.0 stable release focuses on editing existing club data. **Finances and board has passed functional acceptance for the documented fields.** Ship the existing identity, stadium, squad, staff and history edits within their documented compatibility. Keep future improvements in small milestones below, with their own acceptance criteria.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha 1 — Identity and links** | Open a profile from club search. Edit full and short names, location, reputation, colours and kits. Search for, add, replace or remove supported rivalries and club relationships. | Distinguish same-name clubs across search pages by stadium city and country, adding division and club ID as needed. Check that kit swatches match the save palette in the picker and the selected field. Check accented names, location references and visual identity in CM. Check both clubs after a rivalry edit and verify whether the save requires updating both directions. |
| **Alpha 2 — Stadium, facilities and supporters** | Edit main and alternative stadium links, capacities, seating and expansion limits. Include training and youth facilities, attendance and season-ticket counts. Show recognised ticket-price information. | Test a stadium move and a shared stadium edit. Check the affected clubs, capacity consistency, and the venue and attendance of a home match. A newly scheduled home friendly used Arena MRV. The shared Elland Road edit was re-saved after Leeds hosted Wrexham before 23,556 spectators. [Stadium move](docs/release-validation.md#arena-mrv-e-capacidade-de-expansão) · [Shared stadium](docs/release-validation.md#carnês-em-estádio-compartilhado) |
| **Beta 1 — Finances and board** | Edit the balance, transfer budget adjustment, supported wage inputs, recorded income and expenses, immediate investment credits, financial status, board roles and targets. Show the current budget estimate, wage bill and saved financial notices. | Compare the budget estimate with CM, including a negative balance. Verify currency changes preserve staged edits. Export and read back the stored amounts and board edits, then advance through a financial update and verify the edited inputs and recalculated totals. |
| **Beta 2 — Squad, youth and staff** | Move players among the first team, reserves and supported linked clubs. Include managers, staff, roles and contracts where stored. Open the v2.0 transfer, loan and release actions from the club squad. | Check squads, contracts, roles and registrations after reopening the copy. Test an internal reassignment, a move between clubs and a manager swap with updated staff records. |
| **Beta 3 — Competitions and history** | Edit links to existing competitions and divisions, seasons, placings, titles, records and club statistics. Support division changes after mapping entries, fixtures, promotion and relegation rules. | Check history and totals in CM. For division changes, verify entrants, fixture generation and season rollover. |
| **Release — Profile and combined review** | Organise the profile into **Identity and links**, **Stadium and facilities**, **Finances and board**, **Squad and staff** and **Competitions and history**. Review old and new values, undo individual edits and export club and player changes in one copy. | Maintain a field matrix by save version. Edit a club and player in the same copy, open it in CM and advance. Re-save and read back the edited records to verify that unrelated data was preserved. |
| **Club profile layout** | Use compact fields and collapsible groups within the five sections. Keep the main club details, first-team stadium, staff contracts and honours directly accessible. | Open a save in Tauri at 1024 × 768. Check all five sections, stage an edit in a collapsible group and verify that Review reopens the group and focuses the edited field. |

Version 3.0 edits existing clubs. Creating, merging and deleting clubs is deferred to future milestones. The compatibility matrix records which fields can be edited or viewed. For shared stadiums, relationships, contracts and registrations, the review lists affected records before export. [Club editing compatibility](docs/compatibility.md#club-editing-in-30-preview) · [Technical history (Portuguese)](docs/roadmap-history.md#v300--edição-de-clubes)

### Previews and goals for the stable 3.0 release

The 3.0 release includes club editing, the save overview and quick squad edits. The signed RC1 passed installation, automatic update from beta.12, save opening and preservation, and removal. [Release acceptance checklist (Portuguese)](docs/release-validation.md#aceite-do-lançamento-da-v30)

Each beta focuses on one deliverable. Record the evidence for each goal in the compatibility matrix. For write validation, open the copy in CM, advance and re-save to a new file. Read back the change and verify the source save's hash. For format investigations, record the versions, blocks and samples covered and leave inconclusive fields open. [Detailed v3.0 matrix (Portuguese)](docs/release-validation.md#matriz-de-compatibilidade-da-v30)

| Version | Deliverable | Completion criteria |
| --- | --- | --- |
| **3.0.0-beta.11** | Validate Uruguayan division swaps | **Complete.** CM re-saved Torque–Plaza Colonia and Torque–Cerro after both clubs in each pair played in their new divisions. The Torque–Cerro export preserved 18 existing statistics rows. Entries and results were checked, and Torque–Fénix passed the season rollover. [Uruguayan evidence (Portuguese)](docs/release-validation.md#cópias-experimentais-da-troca-uruguaia) |
| **3.0.0-beta.12** | Validate the Argentine division swap | **1. Complete.** CM re-saved Boca Juniors–Acassuso after both clubs played in their new divisions. Group assignments, fixtures and standings were checked. **2. Complete.** The 2028 re-save confirmed the entrants, new fixtures, archived 2027 results and both clubs' previous divisions and finishes. [Opening rounds (Portuguese)](docs/release-validation.md#cópia-experimental-da-troca-argentina) · [Rollover (Portuguese)](docs/release-validation.md#virada-da-temporada-argentina) |
| **3.0.0-beta.13** | Validate the Portuguese division swap | **1. Complete.** Restructures re-saved Vizela–Belenenses after three matches for each club in its new division. The single table and both groups were checked. **2. Complete.** The 2027/28 re-save confirmed entrants, fixtures, archived scores and the previous divisions and finishes of both clubs. [Portuguese evidence (Portuguese)](docs/release-validation.md#virada-da-temporada-portuguesa) |
| **3.0.0-beta.14** | Validate the existing identity and stadium edits | Highbury and Parc des Princes retained the expected candidate lists after capacity edits. The Brazilian, Uruguayan and UEFA Super Cup controls verified home grounds, ranked candidates or scored venues in the scenarios tested. [Identity and stadium matrix (Portuguese)](docs/release-validation.md#matriz-de-compatibilidade-da-v30) · [Venue evidence (Portuguese)](docs/release-validation.md#supercopa-europeia-com-país-sede-explícito) |
| **3.0.0-beta.15** | Finish Finances and board | **Functional acceptance complete.** The Arsenal test covered the currency change, review, individual undo, export and the monthly close in CM. The field matrix records successful re-saves for the transfer budget adjustment, recorded wage inputs, income and expenses, investment credits and board roles and targets, including fields CM recalculates. [Finance matrix (Portuguese)](docs/release-validation.md#finanças-e-diretoria) |
| **3.0.0-rc.1** | Prepare the stable release | The production-signed installer passed installation, save opening, preservation and removal on the available Windows installation. The source commit and installer hash are recorded. The public beta.12 detected, downloaded and restarted into the candidate. [Release acceptance checklist (Portuguese)](docs/release-validation.md#aceite-do-lançamento-da-v30) |

The stadium review also found that some division swaps retained the previous home club's stadium. The editor now updates those fixtures when the stadium matches one of the outgoing club's registered grounds. In Restructures, the February 17 re-save confirmed Acassuso's 1–2 loss to Unión at La Quema and Boca Juniors' 2–0 win over Gimnasia de Jujuy at La Bombonera. Both match reports matched the dates and teams, and all 31 corrected home venue references persisted. [Argentine venue re-saves (Portuguese)](docs/release-validation.md#cópia-experimental-da-troca-argentina)

**Beta.14 — Combined stadium and division edit.** Staging the stadium move and division swap in either order produced the same export. Restructures showed Boca Juniors beating Gimnasia de Jujuy 4–1 at Arena do Grêmio on February 13. The February 17 re-save confirmed the result and venue and retained all 17 Boca Juniors home league fixtures at Arena do Grêmio and all 14 Acassuso home league fixtures at La Quema. [Combined edit evidence (Portuguese)](docs/release-validation.md#cópia-experimental-da-troca-argentina)

**Beta.14 — Restructures B-team links.** The editor loaded all 330 pairs from the tested installation with the February 17 re-save and opened the FC Lausanne-Sport II squad from the first team's club profile. [Club link evidence (Portuguese)](docs/save-format.md#equipes-vinculadas-no-cm-3968)

**Beta.15 — Staff moves between clubs.** Three moves observed in Restructures re-saves retained their contract indices and updated the club references and staff slots. Two April diagnostic copies moved Bethan Cooper from Maidstone United to Leeds United and differed only in the recorded Leeds wage bill. Restructures re-saved both after processing the round and retained the new club, role, contract and respective wage bills. By 2 May, both wage bills had converged to £500,157 and the April wage expenses matched. Restructures also opened the core export, processed the 13 April fixtures and re-saved the move with the original wage and expiry. The Windows UI opened the same source, staged and reviewed the move, and exported a byte-identical copy. The Windows UI also hired an unattached physiotherapist for Chicago Fire. Restructures opened the export, played fixtures and re-saved it with the new contract and club slot intact. The official game retained a Wolverhampton-to-Blackburn scout move and a new Arsenal scout contract after playing Champions Cup fixtures and re-saving. The official 3.9.68 also processed Champions Cup fixtures and re-saved a single export with hires at Arsenal and Chelsea. Both staff slots, primary contract indices and full contract records survived the re-save. [Staff move evidence (Portuguese)](docs/release-validation.md#contratações-da-comissão-observadas-no-restructures)

### Remaining v3.0 acceptance work

| Area | Release criteria |
| --- | --- |
| Finances and board | **Complete for the documented fields.** See the field-by-field re-save evidence and the combined balance and budget review. [Financial evidence (Portuguese)](docs/release-validation.md#finanças-e-diretoria) |
| Release candidate | The production-signed candidate passed installation, opening and preserving a save, and removal on the available Windows installation. Running its installer over the public beta.12 also preserved the save. The public beta.12 updater also passed detection, download, restart, save opening and preservation, and removal. [Release acceptance checklist (Portuguese)](docs/release-validation.md#aceite-do-lançamento-da-v30) |

### Club editing follow-ups after 3.0

| Small milestone | Acceptance criteria |
| --- | --- |
| Separate club nickname | Identify a saved field and verify a rename in CM. |
| Founding year | Identify a saved field and verify that CM displays and re-saves the edited year. |
| Additional affiliations | Identify one relationship beyond supported linked teams and verify both clubs after editing it. |
| Pitch dimensions | Identify physical pitch dimensions in saved records and verify them in CM. |
| Ticket pricing | Identify editable unit prices and verify the displayed price and resulting receipts. |
| Neutral venue scoring | Validate one additional competition or selection rule per milestone, using the fixture and saved reservation. |
| Debt due dates | Identify a stored due date and verify the processed payment in a re-save. |
| Recurring sponsorship | Identify stored terms and verify a recurring payment over its recorded period. |
| Youth squad format | Determine whether either supported game stores a separate internal youth squad. If confirmed, define a separate editing milestone. |
| Additional competitions and club records | Add one division swap, competition format or record category at a time and validate the affected saves. |

## v3.1.0 — Quick edits

| Deliverable | Acceptance criteria |
| --- | --- |
| Keep every quick edit visible and stage squad recovery, injury and suspension removal, balance credits, CA and PA minimums, and maximum ratings for selected attribute groups directly into Review. Offer an optional player picker for ability and attribute edits. | Use each shortcut and check that staging opens Review. Check the optional match-fitness change and finance bounds. Select players for ability and attribute edits, then verify that excluded players and unrelated fields keep their values. Undo a row and a batch, export a copy and reread it. |

## v4.0.0 — Staff editing

Add a **Staff** directory and individual profiles for managers, assistant managers, coaches, scouts and physiotherapists. Build on the role changes, contract edits, moves and hires already available from club profiles. [Existing staff coverage (Portuguese)](docs/release-validation.md#elenco-e-comissão)

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Directory and profiles** | Search staff by name and filter by role, club and employment status. Open profiles from search or from the club's staff list. Show the current club, role and active contract when confirmed, and use the existing wage and expiry edits from the profile. | Find employed and unattached staff, distinguish people with the same name and restore search filters on return. Stage a wage and expiry change, review and undo either field, and re-save the remaining change in CM. |
| **Beta — Attributes and staff profile** | Edit confirmed coaching, scouting and medical attributes, reputation and role preferences. Show saved and proposed values and identify fields with uncertain mappings. | Compare displayed ratings and bounds with CM for the supported roles. Re-save edits and verify the values, the person's contract and any player fields on a dual-role record. |
| **Release — Staff appointments and departures** | Bring supported hires, club moves and role changes into the staff profile. Add releases and appointments to vacant manager positions where the saved links and contract handling have been validated. Review the changes to each affected club, staff slot and contract together. | In CM, advance and re-save a hire, transfer, role change, release and manager appointment wherever advertised. Check the person, contract and affected staff lists, including linked teams where supported. Verify that an invalid or ambiguous vacancy prevents staging and that undo preserves unrelated edits. |

Record coverage by operation, role and game version. Start with the original CM 3.9.68 and Restructures 26/27 V1.1. Verify exported copies through the Windows app and confirm persistence after advancing and re-saving in CM.

## v5.0.0 — Competitions and career rules

The **Competitions** screen will edit existing leagues and cups directly and allow review of affected clubs, phases and matches.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Entrants and groups** | Browse leagues, cups, phases and groups. Add, remove or replace entrants and move clubs between groups in supported phases. | Open the copy in CM and check entries, groups and affected clubs. Test duplicates, available places and conflicts with played matches. |
| **Beta — Fixtures and standings** | Reschedule future matches and add or remove points deductions, with a review of the impact on the table. | Verify that CM plays the match on the new date, updates the table with the deduction and preserves played results. Check fixture clashes for both clubs. |
| **Release — Season rules** | Edit ranking criteria, qualifying places, promotion and relegation rules where the save fields have been confirmed. Show expected effects before export. | Open the copy in CM, play a round and complete the season. Check that the next season has the expected entrants, places and fixtures. Re-save in CM and verify the records. |

The compatibility matrix will identify which rules live in the save and which depend on the executable. Tests must include at least one league and one cup in the original 3.9.68, plus competitions advertised as supported in patches. Compressed save support can ship independently of v5.0.

## v6.0.0 — Batch editing and save comparison

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Batch editing** | Filter players, clubs and competitions, select records and stage an edit for the group. Preview previous and proposed values for each record and allow item removal before confirmation. | Apply changes to players and clubs in one session. Test an empty selection, exclusions in the preview and unsupported fields. Confirm that only approved entries reach the review. |
| **Beta — Save comparison** | Open two copies of the same career in read-only mode. Show changed fields and records present in only one copy. Stage selected differences when the record match and links can be confirmed. | Compare copies with known player, club and competition changes. Show ambiguous matches and verify they are view-only. |
| **Release — Presets and history** | Save, edit and reuse sets of filters and operations. Preview each run. Record the execution, affected records, old and new values and exported copy. Undo an entire batch or remove individual pending changes before export. | Reuse a preset in another supported career, test the preview with unavailable fields and verify that the history matches the actions taken. Test overlapping batches and confirm that undoing one preserves the other edits. |

For release testing, apply batches to players and clubs, undo some changes and export a copy. Compare exported fields with the final review, verify the original hash and load the copy in CM. Advance the career, re-save in CM and confirm that the approved edits persisted. Compressed save support remains a separate deliverable.

## v7.0.0 — Squad and club management assistant

The assistant uses the human-controlled club's active tactic to suggest decisions for the next match and support squad planning.

| Milestone | Deliverable | Acceptance criteria |
| --- | --- | --- |
| **Alpha — Suggested lineup and bench** | Read the active tactic and suggest starters and substitutes by formation slot, taking position, side, relevant attributes, condition and availability into account. Explain selections, show alternatives and let users lock their own choices before recalculating. Offer best available XI, rotation and youth development modes. | Compare the formation with CM. Test injuries, suspensions, eligibility, an incomplete bench and players who cover several positions. Check that suggestions respect locked choices, list each player once and flag slots without an eligible player. |
| **Beta — Depth chart** | Show potential starters and backups by formation slot. Flag players used out of position and positions with limited cover. Open a player profile or recruitment search from a slot. | Change the active tactic between two saves of the same career and verify that slots and coverage follow the formation. Test positions with no backup and players who cover several slots to identify when one absence leaves multiple gaps. |
| **Release — Management hub** | Combine lineup, depth chart, upcoming fixtures, availability and rest alerts, expiring contracts, loan returns and recruitment priorities. Link alerts to the relevant profile, squad or search. | Compare dates and alerts with the save and CM. Advance and reopen the career to verify that the next match, unavailable players and deadlines update. Check that shortcuts open the correct profile or search. |

If the active tactic is unavailable, users can choose a formation for analysis. Missing data, such as eligibility or availability, is shown as unknown. Writing lineups to a save is deferred until starter and bench changes have been validated and the export opens in CM.

## Acceptance criteria for v2.0 through v7.0

- Before enabling a field, document its block, position, representation, bounds and references. Start with the original CM 3.9.68 and record coverage for each tested patch, including the Cruzeiro sample.
- Validate fields and links in the Rust core. Keep the review and **Export copy** flow in Tauri, open the source in read-only mode and prevent overwriting existing files.
- Use synthetic samples to test bounds and byte preservation. When an edit updates references, check the affected records too. Test the workflow on Windows, then read back saves advanced and re-saved in CM.
- Keep compressed save detection and guidance. Include search, squad navigation and CA and PA editing in regression checks.
- On Windows, test the integrated title bar. Drag, resize, minimise, maximise, restore and close the window. Open a career from the home screen and verify navigation to **Clubs**. With a career open, verify **Open another save** in the header.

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
| **Stage 1 — Main workflow in Portuguese and English** | Typed catalogues for Brazilian Portuguese and British English. The language selector in **Settings** remembers the choice. On first use, prefer a supported system language and fall back to Brazilian Portuguese. Localise opening and recent saves, navigation, search, review and export, including their dialogs, accessible labels and file errors. | In Tauri, open a save, stage an edit, switch languages with the career still open and export a copy. Check that search filters, profile drafts and staged edits survive the switch, and that the choice persists on restart. Check invalid saves and existing export destinations. |
| **Stage 2 — Profiles and remaining text** | Localise player and club profiles, review fields and values, About, update messages and Rust diagnostics. Use stable identifiers for player attributes, groups, international squads and updater errors. | Switch languages with an unsubmitted profile edit and again from Review. Check the field labels, values and diagnostics in both languages. Use a signed local feed to download, install and reopen the updated app in each language. Check catalogue keys, diagnostic coverage and interpolation parameters. Keep the names stored in the save and format its values for the selected language. |
