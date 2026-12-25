# Release Notes

## 5.3.0

- Open **Save integrity** to find missing player preference links, unknown references, duplicate preference IDs and shared records. Search by player, club or person ID.
- In Restructures 26/27 V1.1, add a first preference to an eligible player or choose **Repair in bulk** to create empty records across the save. The batch skips ambiguous profiles and individual creations already staged. Search filters do not limit the batch.
- Review or undo the batch as one change, keeping individual edits. Export to a new file. In the tested career, all 41 new records survived advancing and re-saving in CM.

## 5.2.0

- Combine multiple positions and sides in advanced player search. Type a country name to find a nationality.
- Choose appearance payments at 1, 10, 20, 30, 40 or 50 matches. For completed deals with a known counter, choose a future target. If a player has made 14 league appearances and an old clause says 5, open the club's finances and select 20 or a later target. The editor keeps the 14 appearances and does not issue a retroactive payment.
- Prevent manual changes to international appearances from skipping an active payment. Check the 255-cap limit and reject sale fees that would overflow the game's calculation for an existing sell-on clause.
- Check ability, morale, fitness, shirt numbers, injury recovery and staff wages in the form before staging changes.
- **Preview**. Review retirement forecasts and announcements, reschedule or cancel a recorded retirement, and manage squad concerns and teammate preferences. In-game persistence of these edits is still under review. Keep the original save and test changes in a separate copy.

## 5.1.0

- Swap clubs between groups in the Argentine top division in Restructures 26/27 V1.1. The editor updates both phases and the aggregate table together before play starts. Both phases must have the same two groups of 15 clubs.
- Review the final English top-flight standings before rollover. Compare saved positions and projected rankings while points and tiebreakers are locked.
- Check both English playoff semifinals before offering an extra promotion place. The editor now checks the aggregate score, extra time and penalties against the clubs that reached the final.
- Restore a single missing UEFA Cup registration before the 2001 or 2002 draw in official CM 3.9.68. The editor checks the club, statistics and entry lists before offering a repair. Reopen the exported copy before changing allocations or swapping places.
- See [compatibility notes](docs/compatibility.md) for the 2001 and 2002 UEFA Cup draws, rescheduled matches, state championship registrations and changes to legend ratings as a career progresses.

## 5.0.0

- Open **Quick actions** from any player tab to transform a player, copy attributes or sign them for a managed club. Preview a next-day transfer at the club’s asking price with the current weekly wage and a five-year contract. Edit the terms before staging or open an existing agreement.
- Choose from 12 **CM legends** including Tsigalko, Tó Madeira, Cherno Samba, Chiotis and Frey. Compare a historical career profile with a simulated peak, choose which fields to copy and undo the transformation as a single change. Goalkeeping ratings and positions can be selected separately.
- Check squad depth, succession and contract costs. Find recruitment options by position, side, fee and wage. Customise player search columns and review proposed changes to visible ratings.
- Try the **Competitions** preview for supported fixtures, registrations, standings, points deductions, promotion rules and qualification places. Coverage varies by save and competition. Check [save compatibility](docs/compatibility.md) before exporting.
- Adjust the theme, text size and layout density. The editor remembers window settings and distinguishes drafts from staged changes.

Keep your original save. The editor exports to a new file. All 24 legend profiles passed editor export and read-back tests with synthetic saves. In-game progression and re-saving for these profiles are still pending.

## 4.1.0

- Take charge of a senior national team from Home while keeping your club job. Stage an offer for a recognised vacancy or replace an eligible AI manager. Supported Restructures saves can record the departure and prepare the offer in one export, preserving the outgoing manager's club job and avoiding duplicate vacancies. Accept the offer in the game's news. [Validation](docs/release-validation.md#substituição-do-treinador-da-seleção)
- Search Players with advanced filters for position, side, age, nationality, club affiliation, ability, contract terms, transfer status, finances, reputation and attributes. Sort by age or classic CM Scout rating, and filter by the scout rating and its throw-in conversion. [Validation](docs/release-validation.md#busca-avançada-de-jogadores)
- Preview and stage World-class star and Wonderkid transformations from a player's profile, then undo the whole transformation from Review. Wonderkid is available through age 21 and preserves current ability and date of birth.
- Edit or cancel supported agreed transfers from the player's contract profile. Export changes when scheduled transfers are stored out of date order.
- Use the compatible game installation's euro exchange rate. In club finances, use a positive cash balance as the transfer budget target and preview the required adjustment and any limits.
- Use the redesigned Home with managed-club shortcuts, grouped quick edits and a dedicated panel for the selected action. Follow contextual breadcrumbs across club, squad, player and staff screens. Staff filters stay visible while the results scroll.

## 4.0.1

- Add Leandro Souza's LinkedIn profile to the README and the app's About dialog.
- Refresh the v4.0 screenshots and compatibility documentation.
- Include the project's MIT licence and author credit in the Windows installer.

## 4.0.0

- Add a Staff directory with name search and filters for role, club and employment status. Sort by name, role or club, and open staff profiles from the directory or the club's staff table.
- Stage weekly wage, contract expiry, reputation and supported coaching, scouting and physiotherapy ratings from a staff profile. Review saved and proposed values and undo fields individually.
- Edit a staff member's coaching style as Fitness-based, General or Technique-based.
- Switch between Contract, Attributes and Transfers on a staff profile without losing drafts. Open an edited field directly from review.
- Use Previous and Next on a staff profile to follow the filtered directory or the club staff list.
- Start supported hires, club moves, role changes and manager swaps from the staff profile.
- Change the preferred role of eligible unattached staff, release a staff member with a confirmed contract, or schedule an appointment to a recognised manager vacancy.
- Improve the coaching, scouting or physiotherapy ratings of selected staff with role-specific presets and a per-person preview. The default target is 20.
- Renew player and staff contracts in Quick edits. The preview suggests contracts expiring within one in-game year, defaults to adding three years to the existing expiry, and shows the unchanged weekly wage.
- Preview changes to visible player attributes when editing current ability. Apply positional attribute presets with position and side ratings that explain suggested players, edit the selection, and choose either side or both for wide roles.
- Use **Wreck rival** to choose an opposing club and preview lower condition and morale, a negative cash balance, and up to 11 paired injuries and disliked-club preferences. Adjust the targets or choose which occupied preference slot to replace, then undo the entire batch from Review. The Restructures validation confirmed that the same 11 players retained both effects after advancing and re-saving.

## 3.2.0

- Add separate Recruitment and Squad Diagnosis screens that use the club you manage in the save. Review squad depth by formation and start a search from a position that needs cover.
- Filter recruitment by position and side. See up to ten bargains, free agents or young prospects per category and sort the shortlist by clicking a column header.
- Use **Interested only** to apply the game's player-interest rules before selecting the shortlist. Verified against official CM 3.9.68 and Restructures 26/27 V1.1. For a Restructures save stored outside the game folder, select the matching installation in Settings. [Validation](docs/release-validation.md#filtro-apenas-interessados-em-contratações)
- Show colour-coded position badges across the player directory, club squads, recruitment and player profiles. Sort the player directory and club squads by name, position, current ability or potential ability.
- Align fields across player and club profiles and keep transfer and loan forms on separate rows. Fill a transfer offer from the asking price and see the player's current wage alongside the offer.
- Edit the wage contribution and match permissions of active loans on supported saves. Review and undo each field separately. [Loan validation](docs/release-validation.md#edição-do-empréstimo-em-curso-de-matías-viña)

## 3.1.0

- Add quick edits for squad recovery, injury and suspension removal, and club balance credits.
- Raise CA and PA to chosen minimums or maximise selected attribute groups, with an optional player picker for either action.
- Keep all quick edits visible and open Review directly after staging a batch.
- Move player and club search to the save header and give the managed club shortcuts and quick edits the full width of Home.
- Add SVG icons to the sidebar, header and Home actions.
- Detect the club name catalogue and linked B squads from a compatible game installation near the save. Settings also accepts a manually selected game folder.

## 3.0.0

- Edit supported club profiles, including identity, stadium and facilities, finances and board, squad and staff, and competition history. See the [compatibility matrix](docs/release-validation.md#matriz-de-compatibilidade-da-v30) for coverage by game version.
- Open saves on an overview with the career date, unified player and club search, and shortcuts to the club profile, squad, finances and pending changes.
- Raise physical condition or morale to a chosen minimum for the first team, reserves or entire club squad. Preview the values per player, stage the batch, and undo it in Review or export a separate save.
- Filter the player and club directories, sort players by current or potential ability, and review staged changes with search and collapsible groups. Open the exported copy directly from the editor.
- Open up to five recent saves from the start screen and manage language, currency and game installation from Settings.
- Verified that the original CM 3.9.68 and Restructures 26/27 v1.1 opened, advanced and re-saved copies with quick squad edits. [Validation results](docs/release-validation.md#edição-rápida-no-jogo-e-pacote-assinado-da-300)

## 3.0.0-rc.1

- Edit supported balances, transfer budget adjustments, wage inputs, income and expenses, investment credits, board roles and targets. Review or undo individual changes and export a new copy. The Arsenal validation checked a negative balance from the currency change and review through the monthly close in CM. [Finance validation](docs/release-validation.md#finanças-e-diretoria)
- The updater keeps staged edits in the editor and blocks installation until they are exported or undone.

- Restructures B-team links recognise club names with trailing spaces, including FC Lausanne-Sport II.
- The club list shows each club's location. For clubs with the same name and location, it can also show the division and save ID.
- View and edit amounts in the selected game currency. The editor can read the currency from the game installation and shows the exact amount to be written in pounds. [Currency validation](docs/release-validation.md#saldo-e-salário-editados-em-reais-no-cm-3968)
- Changing a stadium's country or capacity updates its eligibility and order in the game's venue selection table. The original 3.9.68 preserved Highbury's entry after advancing and re-saving the edited career. [Stadium validation](docs/release-validation.md#assentos-de-highbury)
- A preseason division swap updates inherited home fixtures that use a registered ground of the outgoing club. Restructures played and re-saved Boca Juniors' first league home match at Arena do Grêmio after a combined stadium move and division swap. [Combined edit validation](docs/release-validation.md#cópia-experimental-da-troca-argentina)
- When a club edit cannot be undone, the review shows the reason next to that field and keeps the edit pending.
- After an update download fails, **About** lets you check for updates again without restarting the editor.
- Club finances preview how pending edits to finances, club reputation, professional status, attendance, training and the main stadium affect the estimated transfer budget.
- Club finances estimate monthly interest payable or receivable on the current balance.
- The financial status help explains how pending changes to balance, reputation and administration affect the displayed rating.
- Transfer instalments show the expected month of the next settlement.
- Club finances show a read-only estimate of the transfer budget using the saved figures for supported game versions.
- Transfer budget estimates recognize country codes saved by the Portuguese installation. All four country limit rules were checked against the original CM 3.9.68. [Budget validation](docs/release-validation.md#prévia-da-verba-com-alterações-combinadas-no-arsenal)
- The currency selector shows the game installation's multiplier for manually selected currencies.
- Opening a save that matches the observed interrupted-write pattern prompts you to use an earlier copy or save again in CM.
- Financial notices show the transfer budget recorded when the notice was issued, when that figure is available.
- Manager swaps distinguish staff and club IDs in vacancies, pending departures, board ultimatums and suspension appeals.

- Move assistant managers, coaches, scouts and physiotherapists to a vacancy for the same role at another club. The review shows the move as one change, and the staff member keeps the active contract. Both game versions re-saved a tested move. [Staff move validation](docs/release-validation.md#contratações-da-comissão-observadas-no-restructures)
- Hire unattached staff from the club's squad and staff section. Choose a candidate with a matching vacancy, then set the saved weekly wage in pounds and the contract end date. Stage one hire per club and review or undo each hire independently before exporting. Both game versions re-saved individual hires. [Staff hire validation](docs/release-validation.md#contratações-da-comissão-observadas-no-restructures)
- Player profiles show the youth academy arrival date when a matching notice is still in the save. [Academy notice evidence](docs/save-format.md#remanejamento-entre-principal-e-reservas)

## 3.0.0-beta.13

- Validated the Vizela–Belenenses preseason swap in Restructures through the opening rounds and season rollover. The 2027/28 save retained the results and previous finishes, and generated the new fixtures. [Portuguese swap validation](docs/release-validation.md#virada-da-temporada-portuguesa)

## 3.0.0-beta.12

- Validated the Boca Juniors–Acassuso preseason swap in Restructures through the opening rounds and season rollover. The 2028 save retained the 2027 results, recorded both clubs' previous finishes and generated fixtures for the new groups. [Argentine swap validation (Portuguese)](docs/release-validation.md#virada-da-temporada-argentina)

## 3.0.0-beta.11

- Switch between Brazilian Portuguese and British English from the footer while keeping the current save and draft open.
- The Windows x64 installer includes the About dialog, automatic update checks and signed downloads from GitHub Releases.
- The competition profile shows both main phases of the Restructures Liga AUF Uruguaya, with the club's position and record in the latest phase with matches. [Montevideo City Torque validation](docs/release-validation.md#primeira-divisão-uruguaia)
- The Restructures Uruguayan second division profile shows the opening group fixtures, the league phase and the cumulative record. [Fénix validation](docs/release-validation.md#segunda-divisão-uruguaia)
- The editor stages preseason swaps between the two Restructures Uruguayan divisions when the fixture lists and tables agree. The game re-saved Torque–Plaza Colonia and Torque–Cerro after the opening rounds. Torque–Fénix also passed the season rollover. [Swap validation](docs/release-validation.md#cópias-experimentais-da-troca-uruguaia)
- Fixture lookup skips obsolete dates for rescheduled games, restoring result counts in the affected divisions. [Rescheduling validation](docs/release-validation.md#primeira-divisão-uruguaia)

## 3.0.0-beta.10

- The competition profile shows group fixtures for the top two Restructures Argentine divisions. In the first division, it shows totals for both phases. [Argentine save validation](docs/release-validation.md#calendário-dos-grupos-na-argentina)
- The profile shows the saved position and the overall, home and away group records after checking the club's results against the table. [Argentine standings](docs/release-validation.md#calendário-dos-grupos-na-argentina)
- The profile stages swaps between the top two Restructures Argentine divisions before the season starts, with review and undo for both clubs. The export passed a binary comparison. In-game testing is pending. [Argentine swap](docs/release-validation.md#cópia-experimental-da-troca-argentina)
- The profile shows the Portuguese Liga 3 groups and stages preseason swaps with Liga Portugal 2. The export passed a binary comparison. [Portuguese swap](docs/release-validation.md#troca-entre-liga-portugal-2-e-liga-3)

## 3.0.0-beta.9

- The finance profile shows the latest inbox notice of each type, including sponsorship, stock market listings and end-of-season payments. [Financial notice validation](docs/release-validation.md#notícias-de-patrocínio-e-outros-eventos-financeiros)
- City search accepts a name and country. Stadium search accepts a name and city and reflects pending edits. [Location validation](docs/release-validation.md#localização-do-estádio-principal)

## 3.0.0-beta.8

- The competition profile shows the club's home and away matches, results and goals in recognised tables. [Arsenal and PSG validation](docs/release-validation.md#campanha-em-casa-e-fora)
- The stadium profile shows the base match ticket price using the saved or staged reputation and professional status. [Arsenal and PSG validation](docs/release-validation.md#preço-base-do-ingresso)
- The finance profile shows the net instalment reserve used to calculate transfer funds and reflects pending edits for both clubs. [Cruzeiro and Palmeiras validation](docs/release-validation.md#parcelas-de-transferências-concluídas)
- The stadium profile shows the base season ticket price using the saved or staged reputation. [Arsenal validation](docs/release-validation.md#preço-base-do-carnê-do-arsenal)

## 3.0.0-beta.7

- Chilean preseason swaps accept tables with statistics for other clubs if both rows being replaced are empty. The export preserves the populated rows. [Audax and La Serena validation](docs/release-validation.md#calendários-das-divisões-chilenas)
- In Restructures 26/27 V1.1, setting the highest recorded wage to zero lowered the maximum offer to Cássio. The game recalculated the field after the career advanced. [Cruzeiro validation](docs/release-validation.md#maior-salário-registrado-e-propostas-a-jogadores)
- The finance profile shows the expected final settlement month for each instalment commitment using the saved or staged payment term.
- The finance profile shows the monthly interest rate for the saved or staged balance and reputation.
- The finance profile stages a sponsorship payment or capital injection in the balance and in the monthly and season Investments totals as one operation.

## 3.0.0-beta.6

- The finance profile allows a further instalment edit after month-end when the two clubs' reserves identify its contribution among other commitments. [Cruzeiro and Palmeiras validation](docs/release-validation.md#parcelas-de-transferências-concluídas)
- In Restructures 26/27 V1.1, a swap between the Chilean divisions can move a league fixture to Sunday when its only clash is with the League Cup on Saturday. The review shows both dates and the opponent. [Audax and Antofagasta validation](docs/release-validation.md#calendários-das-divisões-chilenas)

## 3.0.0-beta.5

- The club profile shows the registered secondary competition when the save contains a recognised reference, such as a state championship.
- In Restructures 26/27 V1.1, the profile allows two clubs to swap between the Mineiro and Paranaense championships after both competitions finish. The review groups the changes for both clubs, and the game generates their entries for the following season.

## 3.0.0-beta.4

- The finance profile allows editing the highest recorded wage to adjust the maximum player offer until the next payroll recalculation. [Arsenal validation](docs/release-validation.md#maior-salário-registrado-e-propostas-a-jogadores)
- The statement identifies **Investments** as the line item for sponsorship and board contributions. [Save format](docs/save-format.md#situação-financeira)

## 3.0.0-beta.3

- The club profile allows editing the season ticket ratio used for gate receipts, with field-level review and undo.
- Corrections to the year of an existing top-three finish are limited to the career's current calendar year or earlier. Placings can be corrected while retaining a future year already in the save.
- The Restructures 26/27 V1.1 Série B table stays visible after the promotion play-offs are created. The profile shows progress in the regular season and play-offs. [Série B and Série C validation](docs/release-validation.md#troca-entre-as-séries-b-e-c-brasileiras)
- The profile explains when the game applies the preferred home match day. In the original CM, Arsenal's change to Sunday took effect when its new fixtures were generated. [Fixture validation](docs/release-validation.md#dia-preferido-dos-jogos-do-arsenal)

## 3.0.0-beta.2

- The profile allows correcting the year and competition for all-time highest and lowest finish records. The review shows division names and supports field-level undo.
- The original CM 3.9.68 preserved Arsenal's edited years and competition after advancing and re-saving. [Record validation](docs/release-validation.md#recordes-de-colocação-do-arsenal)
- The clean Windows installation test uses a combined club and player export as its reference. [Verification procedure](docs/release-validation.md#verificação-opcional-em-um-windows-limpo)

## 3.0.0-beta.1

- The club profile brings together identity, stadiums, finances, squad, staff, competitions and history.
- Editing covers stadium links and capacity, financial statements, board targets, staff contracts, records and top-three finishes in recognised formats.
- The squad view supports squad reassignment and provides shortcuts to player profile operations. The review shows field-level changes and operations that affect multiple clubs.
- Division swaps are available before the opening round in recognised fixture lists. The review combines club and player changes in one export.
- The matrix records what can be edited, viewed and re-saved in each format. [Preview compatibility](docs/compatibility.md#club-editing-in-30-preview)

## 2.0.0

- The player profile supports edits to identity, attributes, positions, preferences, fitness, squad status, contracts, career history and international duty.
- Contract editing includes wages, dates, bonuses and clauses, as well as scheduled transfers, loans, recalls and releases in supported scenarios.
- The history view supports editing club records and international totals. Players can be called up or removed from supported national squads.
- The review shows previous and new values by player, supports undoing individual changes and exports edits for multiple players in one copy.
- The release form and review explain that the club board can veto a player's departure when CM processes the queue.
- The local Windows x64 package was validated with saves from the original CM 3.9.68 and Restructures 26/27 V1.1. [Player editing compatibility](docs/compatibility.md#player-editing-in-200)

## 2.0.0-beta.4

- Edit under-21 call-ups when the national team record contains the fixture date for that age group.
- The profile explains that CM decides on work permits when it processes scheduled transfers.
- Loan validation for England explains when a player needs both a work permit and a contract with another English club.
- New loans can specify whether the player may play in cup matches and against the parent club. The profile shows the saved permissions for active loans.

## 2.0.0-beta.3

- Call up or remove players during recognised international windows and update the club counts for pending fixtures.
- Call up or remove players in the B team while the senior squad is on duty, subject to the B team's own fixture window.
- Create loans for foreign players to Argentine clubs when the Argentine league is active in the save.
- Create loans to English clubs when the player's nationality qualifies for a work permit exemption.
- Create loans between English clubs for players who already hold a work permit.
- Undo birth date and nationality changes in the review when the pending loan remains eligible.
- Update the seasonal loan count when exporting loans to English clubs, including batch edits.
- Validate English loan quotas and restrictions on loans between top-flight clubs using the version recorded in the save.
- Validate the English loan start window in the original CM 3.9.68 and Restructures 26/27 V1.1.
- Show the new contract's wage and expiry date for agreed transfers, including in older editor exports.
- Correct the position of the identifier linking the contract to the transfer in new exports.
- Update the European registration flag for a new loan, following the transition the game uses on return.
- Place the loanee in the destination club's first team while preserving national squad membership.
- Read the season recorded in Argentine divisions when archiving a loanee's statistics.

## 2.0.0-beta.2

- Call up and remove players in senior, B and under-21 national squads, with per-squad limits and shared places between the senior and B teams.
- Protect call-ups while the national side is on duty or within a fixture window already processed by the game.
- Validate all three squads in CM 3.9.68 and Restructures 26/27 V1.1, including clearing the lineup slot when a player is removed.

## 2.0.0-beta.1

- Organise the player profile into sections with inline field validation.
- Edit names, birth dates, nationalities, primary nationality restrictions, CA, PA, attributes and preferences. Throw-ins use the internal value.
- Edit morale, condition, match fitness, injury recovery, active suspensions and squad status.
- Edit contract terms and trial expiry dates. Schedule transfers and releases, and edit loans to supported destinations.
- Archive statistics for the parent club when creating a loan during the season.
- Edit archived history, current-season counts and international totals. Call players up to the senior squad in supported scenarios.
- Update current-club league totals when editing historical appearances and goals.
- Review previous and new values, undo changes by field and export edits for multiple players in one copy.

See [player editing compatibility](docs/compatibility.md#player-editing-in-200) for the available fields and tested scenarios by game version.

## 1.0.0

- Windows x64 desktop editor with an NSIS installer and a Brazilian Portuguese interface.
- Open uncompressed saves, search clubs and players, and browse squads.
- Edit current ability (CA) and potential ability (PA), with a review of previous and new values.
- Export a verified copy with overwrite protection.
- Detect compressed saves and show how to create an uncompressed copy in CM.

See [save compatibility](docs/compatibility.md#initial-release) for the tested configurations.
