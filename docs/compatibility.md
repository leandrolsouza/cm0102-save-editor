# Save Compatibility

The editor runs on Windows 10/11 x64 and opens uncompressed Championship Manager 01/02 saves. If CM saved your career with compression enabled, turn off save compression in the game's options and save a new copy. The editor opens the source in read-only mode and exports to a new `.sav` path.

The original CM 3.9.68 and Restructures 26/27 V1.1 are the primary validation targets. Editing availability depends on the save format, the field and the related records. In-game write validation covers the documented cases where CM loaded the export, advanced and re-saved the career, and the editor read back the result.

## Player preference records in 5.3.0

**Save integrity** checks player links when the preference table is readable. A missing link can occur in a working career. Creating records requires a Restructures 26/27 V1.1 save with a consistent table and an unambiguous player link. Record creation is unavailable in official CM 3.9.68.

In a Cruzeiro career, CM retained an individually added favourite club after three days. In a separate test on the original save, all 41 empty records survived a three-day advance and re-save. The ambiguous profile remained unchanged. [Validation details](release-validation.md#criação-em-lote-de-preferências)

## Competition preview in 5.1.0

In official CM 3.9.68, AEK played both qualifying legs and PAOK entered the first round after a UEFA Cup place swap. Anzhi retained its restored direct entry. Chelsea and Leeds replaced both Charity Shield finalists and the game retained the 0–4 score. These checks cover the 2001 draw and final. The national allocation change survived a September re-save. CM recalculated places at rollover. The two edited countries matched the control career, while six other allocations differed. [Test details](release-validation.md#copa-da-uefa-e-supertaça-inglesa-em-2001)

In the [2002 UEFA Cup draw](release-validation.md#sorteio-da-copa-da-uefa-em-2002), Antalyaspor played both qualifying legs after the editor restored its entry. Gençlerbirligi went straight into the first round. The missing entries in both seasons were introduced in test copies. Repair is available only when the remaining records identify a single club. Export and reopen the repaired copy before editing places.

In official CM 3.9.68, one English league match and one FA Cup tie were played on the revised dates. The editor read both dates and scores from the game's new save. This covers same-year date changes in ordinary fixtures. CM also played the [rescheduled 2001 Charity Shield](release-validation.md#supertaça-inglesa-remarcada) on 11 August. See the [fixture checks](release-validation.md#remarcações-na-liga-e-na-copa-inglesas).

In official CM 3.9.68, an eight-point deduction moved Arsenal below Liverpool in the English Premier Division. After two rounds the editor read back 59 points from 22 wins and one draw. Arsenal finished first on goal difference with 80 points from 28 wins and four draws. Removing the deduction in a separate February copy also persisted through another round and a re-save. See the [standings check](release-validation.md#desconto-de-pontos-do-arsenal-no-cm-3968).

In the same version, placing wins ahead of goal difference changed the English Premier Division standings. After two rounds, three clubs shared 43 points and CM ranked them by wins, then goal difference. With three direct promotion places, the playoff cutoff stayed at third and the last club escaped relegation. The next season reset both the places and the tiebreakers. During the regular season, the editor only exports a return to the standard places (two direct promotions from each of the First and Second Divisions and three from the Third, plus one playoff winner per division). The restoration has been tested with synthetic data only. See the [English rules test](release-validation.md#desempate-e-vagas-na-inglaterra).

In two official 3.9.68 careers, adding a [fourth promotion place after the playoff final](release-validation.md#quarta-vaga-após-os-playoffs-ingleses) moved four clubs each way. The third-placed club and playoff winner both went up. The game generated complete 20- and 24-club schedules and retained the new divisions after a re-save. A [combined test](release-validation.md#três-acessos-adicionais-na-inglaterra) verified extra places across all three boundaries in one rollover. All three playoff winners went up and all four divisions started the next season with complete schedules. This covers one transition when the highest-ranked playoff entrant lost in each division.

In Restructures 26/27 V1.1, CM played the European Super Cup and Tottenham–Everton on their revised dates. Manchester United beat Chelsea in the Community Shield after both finalists changed. Old news items may still name the original teams. See the [dates and results](release-validation.md#premier-league-e-supertaças-no-restructures).

In the same career, all 20 final Premier League positions matched the editor's projection. Leeds finished ahead of Newcastle on goals scored despite a worse goal difference. Arsenal finished sixth with 61 points after a four-point deduction. At rollover, CM cleared the deduction and restored goal difference as the first tiebreaker.

In the [Argentine top division](release-validation.md#grupos-da-primeira-divisão-argentina), both clubs kept their new groups across both schedules. After five matches each, their group and overall points agreed. The second phase had yet to start.

State championship registrations can change again at rollover. In Restructures, three of four reassigned clubs appeared in the requested competition in one test. A second test restored two missing registrations and placed all four selected clubs in the requested championships without changing their national divisions. Check the [new schedules](release-validation.md#estaduais-de-2028-no-restructures) after advancing.

## Staff editing in 4.0.0

- **Staff** lists managers, assistant managers, coaches, scouts and physiotherapists. Recognised dual-role records appear in the relevant staff category.
- The staff profile edits weekly wage and expiry on supported contracts. Manager terms stored separately in the staff record are displayed when confirmed. The editor can change reputation, supported coaching, scouting and physiotherapy ratings, and the preferred role of eligible unattached staff. CM can recalculate ratings as the career advances.
- Coaching style changes persisted after advancing and re-saving in CM 3.9.68 and Restructures 26/27 V1.1. [Validation evidence (Portuguese)](release-validation.md#edição-de-comissão-na-v40)
- Staff actions depend on recognised jobs, contracts and vacancies. A manager appointment selects a candidate for an existing vacancy. CM completes the appointment as the career advances.
- Both the original CM 3.9.68 and Restructures 26/27 V1.1 re-saved exports with a staff release and a completed manager appointment. The Restructures test preserved the edited coaching rating and the dual-role player's club, wage and expiry. See the operation-level results for tested roles and conditions. [Staff validation (Portuguese)](release-validation.md#edição-de-comissão-na-v40)

## Quick edits in 4.0.0

- Player and staff renewals require confirmed fixed-term contracts. The preview uses the current career date and the effective contract expiry. The batch changes expiry and preserves the weekly wage.
- Attribute presets and staff improvements show available edits before staging. Suggestions use saved position and side ratings, or recognised staff roles.
- **Wreck rival** uses the opposing club's first team. A paired injury and disliked-club edit requires an eligible injury target and an individual preference record the editor can safely edit. The Restructures 26/27 V1.1 test re-saved the Atlético Mineiro career after one day and retained both effects for all 11 selected players. The game recalculates condition and can also change morale as the calendar advances. [Quick edits validation (Portuguese)](release-validation.md#visão-geral-e-edição-rápida-do-elenco)

## Player editing

In 5.0.0, the editor exported and reopened all 24 CM legend profiles using synthetic saves. Tests also covered a next-day signing at the asking price and the existing contract after reopening. In 5.1.0, all 24 profiles retained their potential ability and positions after 49 days and a re-save in official CM 3.9.68. Current ability changed for 18 players. Ratings can change as the career progresses. [Profile results](release-validation.md#perfis-de-lendas-em-2001) Peak ratings are simulations based on individual CM 3.9.68 careers.

| Area | Coverage |
| --- | --- |
| Identity and attributes | Names, birth date, nationalities, international eligibility, CA, PA, attributes, positions, foot ability, reputation and preferences were tested in both formats. Birthplace editing is unavailable in the examined formats. |
| Squad and condition | Tests cover squad status, shirt numbers, loan availability, injury recovery and active suspensions. CM can recalculate morale, condition and match fitness as the career advances. |
| Contracts and transfers | Tests cover contract terms, trial expiry, scheduled transfers, selected domestic and international loans, recalls and player releases. Loan eligibility depends on the destination, game version and work permit status. CM processes scheduled transfer work permits and can veto a release. |
| Career and international history | Tests cover archived and active-season statistics, international caps and goals, and call-ups to recognised senior, B and under-21 squads. Call-up editing depends on the fixture window and squad data. |

The Windows x64 installer was tested locally. The installed app exported an ability edit that the original CM 3.9.68 preserved after advancing the career, and a release for Restructures 26/27 V1.1 that matched the queue record from the in-game validation case. Clean Windows installation testing remains pending. [Package validation (Portuguese)](release-validation.md#v200) · [Field-by-field player matrix (Portuguese)](release-validation.md#matriz-de-compatibilidade)

## Club editing

The club profile covers identity and links, stadiums and facilities, finances and board targets, squads and staff, competitions and history. Both the original CM 3.9.68 and Restructures 26/27 V1.1 loaded, advanced and re-saved exports combining club and player edits. Coverage varies by field. [Field-by-field club matrix (Portuguese)](release-validation.md#matriz-de-compatibilidade-da-v30)

The finance tab shows an estimate of the current transfer budget in the selected currency, with a separate preview for pending edits. The amount in a financial notice comes from the date of that notice. Both game versions re-saved edits to the board's transfer budget adjustment and immediate credits recorded under Investments. [Finance validation (Portuguese)](release-validation.md#finanças-e-diretoria)

Sponsorship notices can be read from the manager's inbox when present. The notice format was checked against both game executables and tested with synthetic data. The surveyed saves contained board changes and stock market notices. Debt due dates and sponsorship contract terms remain unmapped. [Financial notice evidence (Portuguese)](release-validation.md#notícias-de-patrocínio-e-outros-eventos-financeiros)

The editor moves staff between clubs with a confirmed vacancy and hires unattached staff into supported roles. The original 3.9.68 and Restructures both retained tested moves and hires after matches and a re-save. The player profile can display an academy arrival date when a matching news item is available. [Staff and player validation (Portuguese)](release-validation.md#contratações-da-comissão-observadas-no-restructures)

| Preseason swap | Validation status |
| --- | --- |
| Original CM 3.9.68, top three English divisions | Tested swaps between adjacent divisions. The game finished the season and generated the next season's fixtures. [Top two divisions (Portuguese)](release-validation.md#troca-de-divisão-antes-da-primeira-rodada-inglesa) · [Second and third divisions (Portuguese)](release-validation.md#troca-entre-segunda-e-terceira-divisões-inglesas) |
| Restructures 26/27 V1.1, selected English, Brazilian, French, Portuguese, German and Chilean divisions | The game re-saved supported swaps. Results and season rollover coverage vary by case. The club matrix lists the tested divisions and conditions. [Competition matrix (Portuguese)](release-validation.md#competições-e-histórico) |
| Restructures 26/27 V1.1, top two Uruguayan divisions | The game re-saved Torque–Plaza Colonia and Torque–Cerro after matches in the new divisions. Torque–Fénix also completed the season rollover. [Uruguayan evidence (Portuguese)](release-validation.md#cópias-experimentais-da-troca-uruguaia) |
| Restructures 26/27 V1.1, top two Argentine divisions | The game re-saved Boca Juniors–Acassuso after matches in both divisions and after the rollover. The 2028 groups, archived scores and previous finishes were checked. [Argentine evidence (Portuguese)](release-validation.md#virada-da-temporada-argentina) |
| Restructures 26/27 V1.1, Liga Portugal 2–Liga 3 | The game re-saved Vizela–Belenenses after the opening rounds and season rollover. The new entrants, fixtures and previous finishes were checked. [Portuguese evidence (Portuguese)](release-validation.md#virada-da-temporada-portuguesa) |

A division swap updates a home fixture when its venue matches a registered ground of the outgoing club. Restructures played and re-saved the corrected Argentine fixtures at La Bombonera and La Quema. A separate export also moved Boca's main stadium to Arena do Grêmio. Restructures showed Boca's first home league match at Arena do Grêmio, and the February 17 re-save confirmed the venue and 4–1 result. [Argentine venue evidence (Portuguese)](release-validation.md#cópia-experimental-da-troca-argentina)

Stadium edits update the saved candidate table and preserve existing venue reservations. The game selects venues when it schedules new fixtures. In Restructures, two runs from the same save selected different grounds for the same Supercopa Rei match. [Neutral venue validation (Portuguese)](release-validation.md#sede-da-supercopa-rei-no-restructures)

The 4.0.0 Windows x64 installer and its updater manifest are published. The updater in 3.2.0 detected and downloaded 4.0.0 during validation. [Public release validation (Portuguese)](release-validation.md#release-pública-400)

## Initial release

Version 1.0.0 was tested for browsing and editing CA and PA. CM loaded the exported Arsenal save from the original 3.9.68 and the Cruzeiro save from CM 26/27 V1.1, advanced each career and preserved the ability edits on re-save. GS Mod 2020 was checked for uncompressed roster browsing and compressed save detection. [Initial release validation (Portuguese)](release-validation.md#v100)
