# Save Compatibility

The editor runs on Windows 10/11 x64 and opens uncompressed Championship Manager 01/02 saves. If CM saved your career with compression enabled, turn off save compression in the game's options and save a new copy. The editor opens the source in read-only mode and exports to a new `.sav` path.

The original CM 3.9.68 and Restructures 26/27 V1.1 are the primary validation targets. Editing availability depends on the save format, the field and the related records. In-game write validation covers the documented cases where CM loaded the export, advanced and re-saved the career, and the editor read back the result.

## Player editing in 2.0.0

| Area | Coverage |
| --- | --- |
| Identity and attributes | Names, birth date, nationalities, international eligibility, CA, PA, attributes, positions, foot ability, reputation and preferences were tested in both formats. Birthplace editing is unavailable in the examined formats. |
| Squad and condition | Tests cover squad status, shirt numbers, loan availability, injury recovery and active suspensions. CM can recalculate morale, condition and match fitness as the career advances. |
| Contracts and transfers | Tests cover contract terms, trial expiry, scheduled transfers, selected domestic and international loans, recalls and player releases. Loan eligibility depends on the destination, game version and work permit status. CM processes scheduled transfer work permits and can veto a release. |
| Career and international history | Tests cover archived and active-season statistics, international caps and goals, and call-ups to recognised senior, B and under-21 squads. Call-up editing depends on the fixture window and squad data. |

The Windows x64 installer was tested locally. The installed app exported an ability edit that the original CM 3.9.68 preserved after advancing the career, and a release for Restructures 26/27 V1.1 that matched the queue record from the in-game validation case. Clean Windows installation testing remains pending. [Package validation (Portuguese)](release-validation.md#v200) · [Field-by-field player matrix (Portuguese)](release-validation.md#matriz-de-compatibilidade)

## Club editing in 3.0 preview

The `3.0.0-beta.12` Windows x64 preview covers club identity and links, stadiums and facilities, finances and board targets, squads and staff, competitions and history. Both the original CM 3.9.68 and Restructures 26/27 V1.1 loaded, advanced and re-saved exports combining club and player edits. Coverage varies by field. [Beta.12 package validation (Portuguese)](release-validation.md#v300-beta12) · [Field-by-field club matrix (Portuguese)](release-validation.md#matriz-de-compatibilidade-da-v30)

| Preseason swap | Validation status |
| --- | --- |
| Original CM 3.9.68, top three English divisions | Tested swaps between adjacent divisions. The game finished the season and generated the next season's fixtures. [Top two divisions (Portuguese)](release-validation.md#troca-de-divisão-antes-da-primeira-rodada-inglesa) · [Second and third divisions (Portuguese)](release-validation.md#troca-entre-segunda-e-terceira-divisões-inglesas) |
| Restructures 26/27 V1.1, selected English, Brazilian, French, Portuguese, German and Chilean divisions | The game re-saved supported swaps. Results and season rollover coverage vary by case. The club matrix lists the tested divisions and conditions. [Competition matrix (Portuguese)](release-validation.md#competições-e-histórico) |
| Restructures 26/27 V1.1, top two Uruguayan divisions | The game re-saved Torque–Plaza Colonia and Torque–Cerro after matches in the new divisions. Torque–Fénix also completed the season rollover. [Uruguayan evidence (Portuguese)](release-validation.md#cópias-experimentais-da-troca-uruguaia) |
| Restructures 26/27 V1.1, top two Argentine divisions | The game re-saved Boca Juniors–Acassuso after matches in both divisions and after the rollover. The 2028 groups, archived scores and previous finishes were checked. [Argentine evidence (Portuguese)](release-validation.md#virada-da-temporada-argentina) |
| Restructures 26/27 V1.1, Liga Portugal 2–Liga 3 | The export passed binary checks. In-game progress and season rollover remain pending. [Portuguese evidence (Portuguese)](release-validation.md#troca-entre-liga-portugal-2-e-liga-3) |

The stable 3.0 release and its clean Windows installer test are pending. [Roadmap](../ROADMAP.md#previews-and-goals-for-the-stable-30-release) · [Release acceptance checklist (Portuguese)](release-validation.md#aceite-do-lançamento-da-v30)

## Initial release

Version 1.0.0 was tested for browsing and editing CA and PA. CM loaded the exported Arsenal save from the original 3.9.68 and the Cruzeiro save from CM 26/27 V1.1, advanced each career and preserved the ability edits on re-save. GS Mod 2020 was checked for uncompressed roster browsing and compressed save detection. [Initial release validation (Portuguese)](release-validation.md#v100)
