use cm_save::{
    Abilities, Error, Index, InjuryRecovery, InternationalRecord, NewLoanRequest, PreferenceIds,
    ProfileEdit, Session, SquadState, TransferRequest,
};
use std::{
    fs,
    io::Cursor,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct FixtureDir(PathBuf);

impl FixtureDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "cm-save-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for FixtureDir {
    fn drop(&mut self) {
        for name in [
            "test.sav",
            "copy.sav",
            "recall.sav",
            "loan.sav",
            "closed-window-source.sav",
            "closed-window-copy.sav",
            "international-source.sav",
            "international-copy.sav",
            "foreign-loan.sav",
            "english-loan.sav",
            "permit-source.sav",
            "permit-loan.sav",
        ] {
            let _ = fs::remove_file(self.0.join(name));
        }
        fs::remove_dir(&self.0).unwrap();
    }
}

fn container(blocks: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data = vec![0; 12 + 268 * blocks.len()];
    put32(&mut data, 0, 3);
    put32(&mut data, 8, blocks.len() as i32);
    for (number, (name, contents)) in blocks.iter().enumerate() {
        let base = 12 + number * 268;
        let offset = data.len() as i32;
        put32(&mut data, base, offset);
        put32(&mut data, base + 4, contents.len() as i32);
        put_text(&mut data, base + 8, name.as_bytes());
        data.extend_from_slice(contents);
    }
    data
}

fn fixture() -> Vec<u8> {
    fixture_with_index(None)
}

#[test]
fn replaces_a_call_up_and_adds_missing_club_count_during_the_fixture_window() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let today = [194, 0, 209, 7, 0, 0, 0, 0];
    let match_day = [195, 0, 209, 7, 0, 0, 0, 0];
    let mut clubs = [0; 2 * 581];
    put_text(&mut clubs, 4, b"Clube A");
    put32(&mut clubs, 581, 1);
    put_text(&mut clubs, 585, b"Clube B");
    let mut nations = [0; 2 * 290];
    put_text(&mut nations, 4, b"Franca");
    put_text(&mut nations, 83, b"FRA");
    nations[284] = 2;
    put32(&mut nations, 290, 1);
    put_text(&mut nations, 294, b"Italia");
    let mut national_clubs = [0; 4 * 581];
    for (team, row) in national_clubs
        .as_chunks_mut::<581>()
        .0
        .iter_mut()
        .enumerate()
    {
        put32(row, 0, 2 + team as i32);
        put_text(row, 4, if team % 2 == 0 { b"Franca" } else { b"Italia" });
        put32(row, 83, (team % 2) as i32);
        put32(row, 207, -1);
        row[215..415].fill(255);
    }
    put32(&mut national_clubs, 215, 0);
    put32(&mut national_clubs, 219, 2);
    let mut staff = [0; 3 * 110];
    let mut players = [0; 3 * 70];
    for (ordinal, club) in [0, 1, -1].into_iter().enumerate() {
        let selected = ordinal != 1;
        let row = &mut staff[ordinal * 110..][..110];
        put32(row, 0, ordinal as i32);
        put32(row, 30, -1);
        put32(row, 36, if selected { 2 } else { -1 });
        row[40] = if selected { 11 } else { 0 };
        put32(row, 57, club);
        row[94] = if selected { 5 } else { 1 };
        let player = 100 + ordinal as i32;
        put32(row, 97, player);
        put32(&mut players, ordinal * 70, player);
    }

    let headers_start = 2 * 110 + 10;
    let records_start = headers_start + 12;
    let mut schedule = vec![0; records_start];
    put_text(&mut schedule, 58, &match_day);
    schedule[66] = 2;
    schedule[headers_start + 4..headers_start + 6].copy_from_slice(&[3, 1]);
    schedule.extend_from_slice(&match_day);
    schedule.push(1);
    schedule.extend_from_slice(b"sufixo");
    let mut fixtures = [0; 4 + 79];
    put32(&mut fixtures, 0, 1);
    let row = &mut fixtures[4..];
    put32(row, 12, 2);
    put32(row, 16, 3);
    row[40..42].copy_from_slice(&match_day[2..4]);
    row[42..44].copy_from_slice(&match_day[..2]);
    row[64] = 1;
    row[67..71].fill(255);
    let mut tactics = [255; 12 + 6 * 145];
    tactics[..8].fill(0);
    put32(&mut tactics, 8, 6);
    let mut general = [0; 3952];
    put_text(&mut general, 3944, &today);
    let original = container(&[
        ("club.dat", &clubs),
        ("staff.dat", &staff),
        ("player.dat", &players),
        ("first_names.dat", &[]),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("nation.dat", &nations),
        ("nat_club.dat", &national_clubs),
        ("national_teams.dat", &schedule),
        ("fixtures_2001.tmp", &fixtures),
        ("tactics.dat", &tactics),
        ("general.dat", &general),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert!(save.stage_call_up(101, 2).is_err());
    save.stage_call_up(100, -1).unwrap();
    save.stage_call_up(101, 2).unwrap();
    save.export(&copy).unwrap();
    let reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened.current_call_up_id(reopened.player(100).unwrap()),
        -1
    );
    assert_eq!(
        reopened.current_call_up_id(reopened.player(101).unwrap()),
        2
    );
    assert_eq!(
        reopened.current_call_up_id(reopened.player(102).unwrap()),
        2
    );
    let index = Index::open(&copy).unwrap();
    let block = index.block("national_teams.dat").unwrap();
    let bytes = fs::read(&copy).unwrap();
    let saved = &bytes[block.offset as usize..][..block.size as usize];
    assert_eq!(&saved[headers_start + 10..records_start], &[3, 1]);
    assert_eq!(&saved[records_start..records_start + 8], &match_day);
    assert_eq!(saved[records_start + 8], 0);
    assert_eq!(&saved[records_start + 9..records_start + 17], &match_day);
    assert_eq!(saved[records_start + 17], 1);
    assert_eq!(&saved[records_start + 18..], b"sufixo");
    assert_eq!(fs::read(&source).unwrap(), original);
}

#[test]
fn edits_b_squad_with_independent_limits_and_shared_roster() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube");
    let mut staff = [0; 440];
    let mut players = [0; 280];
    for (slot, flags) in [4, 8, 0, 0].into_iter().enumerate() {
        let row = &mut staff[slot * 110..][..110];
        put32(row, 0, slot as i32);
        put32(row, 30, -1);
        put32(row, 36, if flags == 0 { -1 } else { 1 });
        row[40] = if flags == 0 { 0 } else { 11 };
        row[94] = flags | 1;
        let id = 10 + slot as i32;
        put32(row, 97, id);
        put32(&mut players, slot * 70, id);
    }
    let mut nation = [0; 290];
    put_text(&mut nation, 4, b"Brasil");
    let mut national_clubs = [0; 1162];
    for (slot, row) in national_clubs
        .as_chunks_mut::<581>()
        .0
        .iter_mut()
        .enumerate()
    {
        put32(row, 0, 1 + slot as i32);
        put_text(row, 4, b"Brasil");
        put32(row, 207, -1);
        row[215..415].fill(255);
    }
    put32(&mut national_clubs, 215, 0);
    put32(&mut national_clubs, 219, 1);
    let mut schedule = [0; 120];
    schedule[66] = 1;
    schedule[86] = 1;
    let mut tactics = [255; 12 + 3 * 145];
    tactics[..8].fill(0);
    put32(&mut tactics, 8, 3);
    let lineup = 12 + 145 + 2;
    put32(&mut tactics, lineup, 0);
    put32(&mut tactics, lineup + 4, 1);
    let mut general = [0; 3952];
    let date = [194, 0, 209, 7, 0, 0, 0, 0];
    put_text(&mut general, 3944, &date);
    let blocks: [(&str, &[u8]); 11] = [
        ("club.dat", &club),
        ("staff.dat", &staff),
        ("player.dat", &players),
        ("first_names.dat", &[]),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("nation.dat", &nation),
        ("nat_club.dat", &national_clubs),
        ("national_teams.dat", &schedule),
        ("tactics.dat", &tactics),
        ("general.dat", &general),
    ];
    let source = container(&blocks);
    fs::write(&path, &source).unwrap();
    let mut save = Session::open(&path).unwrap();
    let b = save.current_call_up_id(save.player(11).unwrap());
    let options = save.call_up_options(save.player(12).unwrap()).unwrap();
    assert!(options.contains(&(1, "Brasil")));
    assert!(options.contains(&(b, "Brasil — Equipe B")));
    let mut duty = schedule.to_vec();
    duty[118..120].copy_from_slice(&1_u16.to_le_bytes());
    duty.extend_from_slice(&[0; 18]);
    put32(&mut duty, 120, 1);
    put32(&mut duty, 124, 447);
    put_text(&mut duty, 128, &[152, 0, 209, 7, 0, 0, 0, 0]);
    put_text(&mut duty, 136, &1000_u16.to_le_bytes());
    let mut locked_blocks = blocks;
    locked_blocks[8].1 = &duty;
    let locked_dir = FixtureDir::new();
    let locked_path = locked_dir.0.join("test.sav");
    fs::write(&locked_path, container(&locked_blocks)).unwrap();
    let mut locked = Session::open(&locked_path).unwrap();
    assert!(locked.call_up(locked.player(11).unwrap()).is_some());
    assert!(locked.call_up_options(locked.player(10).unwrap()).is_none());
    assert_eq!(
        locked.call_up_options(locked.player(12).unwrap()).unwrap(),
        [(b, "Brasil — Equipe B")]
    );
    assert!(locked.stage_call_up(10, -1).is_err());
    locked.stage_call_up(11, -1).unwrap();
    locked.stage_call_up(12, b).unwrap();
    let locked_copy = locked_dir.0.join("copy.sav");
    locked.export(&locked_copy).unwrap();
    let reopened = Session::open(&locked_copy).unwrap();
    assert_eq!(reopened.current_call_up_id(reopened.player(10).unwrap()), 1);
    assert_eq!(reopened.current_call_up_id(reopened.player(12).unwrap()), b);
    let saved_schedule = Index::open(&locked_copy)
        .unwrap()
        .block("national_teams.dat")
        .unwrap();
    let saved = fs::read(&locked_copy).unwrap();
    assert_eq!(&saved[saved_schedule.offset as usize..][..duty.len()], duty);
    let calendar_dir = FixtureDir::new();
    let calendar_path = calendar_dir.0.join("test.sav");
    for (ordinal, protected) in [(195, true), (194, true), (193, true), (192, false)] {
        let mut dated = schedule;
        put_text(&mut dated, 58, &date);
        dated[58] = ordinal;
        let mut calendar_blocks = blocks;
        calendar_blocks[8].1 = &dated;
        fs::write(&calendar_path, container(&calendar_blocks)).unwrap();
        let mut calendar = Session::open(&calendar_path).unwrap();
        assert_eq!(calendar.stage_call_up(10, -1).is_err(), protected);
        assert!(calendar.stage_call_up(11, -1).is_ok());
    }
    put_text(&mut duty, 78, &date);
    let mut both_blocks = blocks;
    both_blocks[8].1 = &duty;
    let both_path = calendar_dir.0.join("copy.sav");
    fs::write(&both_path, container(&both_blocks)).unwrap();
    let mut both = Session::open(&both_path).unwrap();
    assert!(both.stage_call_up(11, -1).is_err());
    assert!(save.stage_call_up(12, 1).is_err());
    assert!(save.stage_call_up(12, b).is_err());
    save.stage_call_up(11, -1).unwrap();
    save.stage_call_up(12, b).unwrap();
    assert!(save.stage_call_up(13, b).is_err());
    assert!(save.stage_call_up(13, 1).is_err());
    save.export(&copy).unwrap();

    put32(&mut staff, 110 + 36, -1);
    staff[110 + 40] = 0;
    staff[110 + 94] = 1;
    put32(&mut staff, 220 + 36, 1);
    staff[220 + 40] = 11;
    put_text(&mut staff, 220 + 41, &date);
    staff[220 + 94] = 9;
    put32(&mut national_clubs, 219, 2);
    put32(&mut tactics, lineup + 4, -1);
    let mut expected = source;
    let index = Index::read(Cursor::new(&expected), expected.len() as u64).unwrap();
    for (name, bytes) in [
        ("staff.dat", staff.as_slice()),
        ("nat_club.dat", national_clubs.as_slice()),
        ("tactics.dat", tactics.as_slice()),
    ] {
        let block = index.block(name).unwrap();
        put_text(&mut expected, block.offset as usize, bytes);
    }
    assert_eq!(fs::read(&copy).unwrap(), expected);
}

fn fixture_with_index(index: Option<&[u8]>) -> Vec<u8> {
    let mut club = [0; 581];
    put32(&mut club, 0, 88);
    put_text(&mut club, 4, b"Atl\xe9tico Clube");
    let mut staff = [0; 330];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    put32(&mut staff, 57, 88);
    put32(&mut staff, 97, 121);
    put32(&mut staff, 110 + 4, 400);
    put32(&mut staff, 110 + 8, -1);
    put32(&mut staff, 110 + 12, -1);
    put32(&mut staff, 110 + 57, 999);
    put32(&mut staff, 110 + 97, 322);
    put32(&mut staff, 220 + 97, 910);
    let mut player = [0; 140];
    put32(&mut player, 0, 121);
    put_text(&mut player, 5, &[144, 0, 180, 0]);
    put32(&mut player, 70, 322);
    put_text(&mut player, 75, &[0, 0, 250, 255]);
    let mut name = [0; 120];
    put_text(&mut name, 0, b"Jo\xe3o");
    put32(&mut name, 55, 77);
    put_text(&mut name, 60, b"Lu\xeds");
    put32(&mut name, 60 + 51, 1);
    let mut common = [0; 120];
    put_text(&mut common, 60, b"J\xf4");
    let mut blocks = vec![
        ("club.dat", &club[..]),
        ("staff.dat", &staff),
        ("player.dat", &player),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &common),
        ("Opaque.dat", b"preserve all bytes"),
    ];
    if let Some(index) = index {
        blocks.push(("index.dat", index));
    }
    container(&blocks)
}

fn put_text(dest: &mut [u8], offset: usize, value: &[u8]) {
    dest[offset..offset + value.len()].copy_from_slice(value);
}

fn put32(dest: &mut [u8], offset: usize, value: i32) {
    put_text(dest, offset, &value.to_le_bytes());
}

#[test]
fn undo_preserves_other_fields_and_other_players() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let original = fixture();
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    save.stage_profile(121, Abilities { ca: 160, pa: 195 }, ["Luís", "", ""])
        .unwrap();
    save.stage(322, Abilities { ca: 101, pa: 110 }).unwrap();
    save.undo_field(121, "ability:ca").unwrap();
    let first = save.player(121).unwrap();
    assert_eq!(save.pending(first).unwrap(), Abilities { ca: 144, pa: 195 });
    assert_eq!(save.pending_names(first).unwrap()[0], "Luís");
    assert_eq!(save.pending(save.player(322).unwrap()).unwrap().ca, 101);
    save.undo_field(121, "name:0").unwrap();
    save.undo_field(121, "ability:pa").unwrap();
    assert_eq!(
        save.changed_players().map(|p| p.id).collect::<Vec<_>>(),
        [322]
    );
    save.export(&copy).unwrap();
    assert_eq!(fs::read(source).unwrap(), original);
    let reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened.player(121).unwrap().abilities,
        Abilities { ca: 144, pa: 180 }
    );
    assert_eq!(
        reopened.player(322).unwrap().abilities,
        Abilities { ca: 101, pa: 110 }
    );
}

#[test]
fn profile_validation_identifies_the_field_without_staging_other_values() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    fs::write(&source, fixture()).unwrap();
    let mut save = Session::open(&source).unwrap();
    let before = save.player(121).unwrap().abilities;
    let invalid_pa = save
        .stage(121, Abilities { pa: 201, ..before })
        .unwrap_err();
    assert_eq!(invalid_pa.field(), Some("pa"));
    let invalid_nation = save
        .stage_full_profile(121, before, ["João", "", ""], "", ["#0", "Inexistente"])
        .unwrap_err();
    assert_eq!(invalid_nation.field(), Some("nation-1"));
    assert!(save.changed_players().next().is_none());
}

#[test]
fn exports_active_season_updates_and_allocates_missing_categories() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let block = |name| {
        let entry = index.block(name).unwrap();
        &base[entry.offset as usize..][..entry.size as usize]
    };
    let mut staff = block("staff.dat").to_vec();
    for i in 0..3 {
        put32(&mut staff, i * 110, i as i32);
        put32(&mut staff, i * 110 + 97, if i < 2 { i as i32 } else { -1 });
    }
    let mut player = block("player.dat").to_vec();
    put32(&mut player, 0, 0);
    put32(&mut player, 70, 1);
    let tail = b"opaque stats tail";
    let mut stats = vec![0; 12 + 64 + 78];
    put32(&mut stats, 0, 2);
    put32(&mut stats, 4, 2);
    put32(&mut stats, 72, 2);
    for row in [8, 40] {
        put_text(&mut stats, row, &[2, 1, 2, 1]);
        put_text(&mut stats, row + 14, &[12, 0]);
    }
    for i in 0..12 {
        put32(&mut stats, 76 + 39 * (i / 6) + 4 * (i % 6), -1);
    }
    put32(&mut stats, 80, 0);
    put32(&mut stats, 96, 1);
    put32(&mut stats, 100, 0);
    put32(&mut stats, 104, 141);
    put32(&mut stats, 139, -1);
    put32(&mut stats, 143, -1);
    put_text(&mut stats, 108, &[6, 0, 4, 0]);
    stats.extend_from_slice(tail);
    let mut history = [0; 4 * 47];
    for (i, (year, club, category, apps, goals, next)) in [
        (1999_u16, 99, 2, 1, 0, 47),
        (1999, 99, 6, 1, 0, 94),
        (2000, 88, 2, 4, 2, 141),
        (2000, 88, 6, 4, 2, -1),
    ]
    .into_iter()
    .enumerate()
    {
        let row = &mut history[47 * i..][..47];
        row[..2].copy_from_slice(&year.to_le_bytes());
        put32(row, 2, club);
        row[6] = apps;
        row[8] = goals;
        row[42] = category << 3;
        put32(row, 43, next);
    }
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| !matches!(*name, "staff.dat" | "player.dat"))
        .map(|(name, _)| (name, block(name)))
        .collect();
    blocks.extend([
        ("staff.dat", staff.as_slice()),
        ("player.dat", player.as_slice()),
        ("player stats.dat", stats.as_slice()),
        ("player stats history.tmp", history.as_slice()),
    ]);
    let bytes = container(&blocks);
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let page = session.career_history(session.player(0).unwrap(), 0, 6);
    let league = page
        .items
        .iter()
        .find(|row| row.current && row.category == 2)
        .unwrap();
    let id = league.id;
    let changed = cm_save::CareerStats {
        starts: 3,
        substitute_apps: 4,
        goals: 4,
        ..league.original
    };
    session.stage_career_history(0, &[(id, changed)]).unwrap();
    let page = session.career_history(session.player(0).unwrap(), 0, 10);
    let archived: Vec<_> = page
        .items
        .iter()
        .filter(|row| !row.current && row.category == 2)
        .map(|row| {
            (
                row.id,
                cm_save::CareerStats {
                    starts: row.original.starts + 1,
                    goals: if row.club_id == 88 { 3 } else { 9 },
                    ..row.original
                },
            )
        })
        .collect();
    let current_club_record = page
        .items
        .iter()
        .find(|row| row.year == 2000 && row.category == 2)
        .unwrap();
    let current_club_history_id = current_club_record.id;
    session.stage_career_history(0, &archived).unwrap();
    session
        .undo_field(0, &format!("history:{current_club_history_id}:goals"))
        .unwrap();
    session.stage_career_history(0, &archived).unwrap();
    assert!(
        session
            .undo_field(0, &format!("history:{}:starts", id + 4))
            .is_err()
    );
    session
        .undo_field(0, &format!("history:{id}:substitute_apps"))
        .unwrap();
    let pending = session.pending_career_history(session.player(0).unwrap());
    for category in [2, 6] {
        let row = pending.iter().find(|row| row.category == category).unwrap();
        assert_eq!(
            row.pending.unwrap(),
            cm_save::CareerStats {
                substitute_apps: 1,
                ..changed
            }
        );
    }
    session.stage_career_history(0, &[(id, changed)]).unwrap();
    session
        .stage_career_history(
            1,
            &[(
                id,
                cm_save::CareerStats {
                    assists: 2,
                    ..changed
                },
            )],
        )
        .unwrap();
    session.export(&copy).unwrap();
    assert_eq!(fs::read(path).unwrap(), bytes);
    let reopened = Session::open(&copy).unwrap();
    let result = fs::read(copy).unwrap();
    let idx = Index::read(Cursor::new(&result), result.len() as u64).unwrap();
    let active = idx.block("player stats.dat").unwrap();
    let data = &result[active.offset as usize..][..active.size as usize];
    assert_eq!(&data[..8], &[102, 0, 0, 0, 4, 0, 0, 0]);
    assert_eq!(&data[11..24], &stats[11..24]);
    assert_eq!(&data[172..176], &[12, 0, 7, 0]);
    assert_eq!(&data[data.len() - tail.len()..], tail);
    for (player, assists) in [(0, 0), (1, 2)] {
        let rows = reopened
            .career_history(reopened.player(player).unwrap(), 0, 6)
            .items;
        for row in rows.iter().filter(|row| matches!(row.category, 2 | 6)) {
            assert_eq!(row.original, cm_save::CareerStats { assists, ..changed });
        }
    }
}

#[test]
fn appends_a_release_without_replacing_existing_queue_entries() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut base, staff + 110, 1);
    put32(&mut base, staff + 220, 2);
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let start = block.offset as usize;
            (name, &base[start..start + block.size as usize])
        })
        .collect();
    let mut general = vec![0; 4007 + 79 * 3];
    put32(&mut general, 3944, (2001 << 16) | 194);
    put32(&mut general, 4003, 3);
    put32(&mut general, 4011, -1);
    for offset in [4007 + 79, 4007 + 158] {
        put32(&mut general, offset, -1);
        put32(&mut general, offset + 4, -1);
    }
    let mut contracts = [0; 8 + 80];
    put32(&mut contracts, 4, 1);
    put32(&mut contracts, 8 + 4, 88);
    put32(&mut contracts, 8 + 12, 1_500);
    put32(&mut contracts, 8 + 37, (2001 << 16) | 181);
    put32(&mut contracts, 8 + 45, (2001 << 16) | 303);
    contracts[8 + 53] = 2;
    put32(&mut contracts, 8 + 74, -1);

    // Empty offers and scouting lists, two club headers, then the staff and club arrays.
    let mut transfer = vec![0; 16 + 300 + 10 + 72 + 18 + 12 + 24 + 2 + 12 + 32];
    let queue = transfer.len();
    transfer.extend([1, 0, 2, 0, 0, 0, 3, 111, 0, 0, 0]);
    transfer.extend([1, 0, 0, 0]);
    transfer.extend([0x5a; 14]);
    transfer.extend([0, 0]);
    blocks.extend([
        ("nat_club.dat", &[0; 581][..]),
        ("general.dat", &general),
        ("contract.dat", &contracts),
        ("transfer.dat", &transfer),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    let abilities = session.player(121).unwrap().abilities;
    let stage = |session: &mut Session, compensation| {
        session.stage_player_profile(
            121,
            ProfileEdit {
                abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: None,
                suspensions: None,
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                new_loan: None,
                release_compensation: compensation,
                transfer: None,
            },
        )
    };
    assert_eq!(
        session.release_status(session.player(121).unwrap()),
        Some((false, None))
    );
    assert!(stage(&mut session, Some(-1)).is_err());
    stage(&mut session, Some(0)).unwrap();
    stage(&mut session, None).unwrap();
    assert!(session.changed_players().next().is_none());
    stage(&mut session, Some(250)).unwrap();
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);

    let actual = fs::read(&copy).unwrap();
    let copy_index = Index::open(&copy).unwrap();
    let block = copy_index.block("transfer.dat").unwrap();
    assert_eq!(block.offset as usize, bytes.len());
    let entry = 12 + 268 * (blocks.len() - 1);
    assert_eq!(actual[..entry], bytes[..entry]);
    assert_eq!(actual[entry + 8..bytes.len()], bytes[entry + 8..]);
    transfer[queue] = 2;
    transfer.splice(queue + 11..queue + 11, [0, 0, 0, 0, 0, 250, 0, 0, 0]);
    assert_eq!(&actual[bytes.len()..], transfer);
    let mut reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened.release_status(reopened.player(121).unwrap()),
        Some((true, None))
    );
    assert!(stage(&mut reopened, Some(250)).is_err());
}

#[test]
fn exports_a_transfer_with_a_release_and_current_contract_edit() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let block = |name| {
        let block = index.block(name).unwrap();
        &base[block.offset as usize..(block.offset + block.size) as usize]
    };
    let mut staff = block("staff.dat").to_vec();
    for (id, club) in [(0, 0), (1, 1), (2, -1)] {
        put32(&mut staff, id as usize * 110, id);
        put32(&mut staff, id as usize * 110 + 57, club);
        put32(
            &mut staff,
            id as usize * 110 + 97,
            if id < 2 { id } else { -1 },
        );
    }
    let mut players = block("player.dat").to_vec();
    put32(&mut players, 0, 0);
    put32(&mut players, 70, 1);
    staff[94] = 6;
    staff[110 + 94] = 9;
    staff[109] = 2;
    staff[110 + 109] = 8;
    let mut nations = [0; 290 * 2];
    put_text(&mut nations, 4, b"Inglaterra");
    put_text(&mut nations, 83, b"ENG");
    put32(&mut nations, 113, 2);
    nations[284] = 2;
    put32(&mut nations, 290, 1);
    put_text(&mut nations, 294, b"Franca");
    put32(&mut nations, 290 + 113, 2);
    let mut stats = vec![0; 12 + 64 + 78];
    for (offset, value) in [(0, 2), (4, 2), (72, 2)] {
        put32(&mut stats, offset, value);
    }
    stats[76..108].fill(0xff);
    stats[115..147].fill(0xff);
    put32(&mut stats, 80, 0);
    put32(&mut stats, 96, 1);
    put32(&mut stats, 100, 0);
    put_text(&mut stats, 108, &[2, 0, 1, 0]);
    for offset in [8, 40] {
        put_text(&mut stats, offset, &[2, 1, 1]);
        put_text(&mut stats, offset + 14, &[20, 0, 45, 0]);
    }
    stats.extend_from_slice(b"opaque stats tail");
    let mut history = [0; 47];
    put_text(&mut history, 0, &2000_u16.to_le_bytes());
    history[42] = 8;
    put32(&mut history, 43, -1);
    let mut clubs = [0; 581 * 2];
    put_text(&mut clubs, 4, b"Origem");
    put32(&mut clubs, 581, 1);
    put_text(&mut clubs, 585, b"Destino");
    clubs[215..415].fill(0xff);
    clubs[581 + 215..581 + 415].fill(0xff);
    put32(&mut clubs, 215, 0);
    put32(&mut clubs, 581 + 215, 1);
    let mut general = [0; 4007 + 79 * 3];
    put32(&mut general, 3944, (2001 << 16) | 194);
    put32(&mut general, 4003, 3);
    for (id, primary) in [0, 1, -1].into_iter().enumerate() {
        put32(&mut general, 4007 + 79 * id, primary);
        put32(&mut general, 4011 + 79 * id, -1);
    }
    let mut contracts = [0; 8 + 160 + 13];
    put32(&mut contracts, 4, 2);
    for id in 0..2 {
        let row = &mut contracts[8 + 80 * id..][..80];
        put32(row, 0, id as i32);
        put32(row, 4, id as i32);
        put32(row, 12, 1_500);
        put32(row, 37, (2001 << 16) | 181);
        put32(row, 45, (2001 << 16) | 303);
        row[53] = 2;
        put32(row, 74, -1);
    }
    contracts[180] = 1;
    let mut transfer = [0; 16 + 300 + 10 + 72 + 18 + 12 + 24 + 2 + 12 + 32 + 8];
    let destination_loan_count = transfer.len() - 8 - 16;
    transfer[destination_loan_count] = 3;
    let training = [8, 0, 0, 0, 0, 0x30, 1, 0, 0, 0, 0, 0];
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| !matches!(*name, "club.dat" | "staff.dat" | "player.dat"))
        .map(|(name, _)| (name, block(name)))
        .collect();
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("staff.dat", &staff[..]),
        ("player.dat", &players[..]),
        ("nation.dat", &nations[..]),
        ("player stats.dat", &stats[..]),
        ("player stats history.tmp", &history[..]),
        ("nat_club.dat", &[][..]),
        ("general.dat", &general[..]),
        ("contract.dat", &contracts[..]),
        ("transfer.dat", &transfer[..]),
        ("training.dat", &training[..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut save = Session::open(&source).unwrap();
    let mut terms = save.contract_terms(save.player(0).unwrap()).unwrap().0;
    terms.wage = 1_600;
    let request = TransferRequest {
        club_id: 1,
        date: "2001-07-16",
        fee: 90_000,
        wage: 2_000,
        contract_end: "2003-06-30",
    };
    let profile = |abilities, contract, transfer, release_compensation, names| ProfileEdit {
        abilities,
        names,
        birth_date: "",
        nationalities: ["Inglaterra", "Inglaterra"],
        international: None,
        attributes: &[],
        preferences: None,
        squad_state: None,
        suspensions: None,
        contract,
        trial_end: None,
        loan_end: None,
        loan_recall: false,
        new_loan: None,
        release_compensation,
        transfer,
    };
    let abilities = save.player(0).unwrap().abilities;
    assert!(save.can_schedule_transfer(save.player(0).unwrap()));
    assert!(
        save.stage_player_profile(
            0,
            profile(
                abilities,
                None,
                Some(TransferRequest {
                    club_id: 0,
                    ..request
                }),
                None,
                ["João", "", ""]
            )
        )
        .is_err()
    );
    save.stage_player_profile(
        0,
        profile(
            abilities,
            Some(terms),
            Some(TransferRequest { ..request }),
            None,
            ["João", "", ""],
        ),
    )
    .unwrap();
    assert_eq!(
        save.pending_transfer(save.player(0).unwrap()).unwrap().wage,
        Some(2_000)
    );
    let abilities = save.player(1).unwrap().abilities;
    save.stage_player_profile(1, profile(abilities, None, None, Some(250), ["", "", ""]))
        .unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let reopened = Session::open(&copy).unwrap();
    let player = reopened.player(0).unwrap();
    let deal = reopened.future_transfer(player).unwrap();
    assert_eq!(
        (deal.club, deal.date.as_str(), deal.fee),
        ("Destino", "2001-07-16", 90_000)
    );
    assert_eq!(deal.wage, Some(2_000));
    assert_eq!(deal.contract_end.as_deref(), Some("2003-06-30"));
    assert_eq!(player.club_id, Some(0));
    assert_eq!(reopened.contract_terms(player).unwrap().0.wage, 1_600);
    assert_eq!(
        reopened.release_status(reopened.player(1).unwrap()),
        Some((true, None))
    );
    assert!(!reopened.can_schedule_transfer(player));
    let index = Index::open(&copy).unwrap();
    let contract = index.block("contract.dat").unwrap();
    let actual = fs::read(&copy).unwrap();
    let accepted = &actual[contract.offset as usize + 178..][..111];
    let scheduled_staff = index.block("staff.dat").unwrap().offset as usize;
    assert_eq!(actual[scheduled_staff + 109], 2);
    assert_eq!(i32::from_le_bytes(accepted[4..8].try_into().unwrap()), 1);
    assert_eq!(i32::from_le_bytes(accepted[8..12].try_into().unwrap()), 0);
    assert_eq!(
        i32::from_le_bytes(accepted[12..16].try_into().unwrap()),
        2_000
    );
    assert_eq!(accepted[98], 1);

    let abilities = save.player(0).unwrap().abilities;
    let loan_profile = |wage_share| ProfileEdit {
        new_loan: Some(NewLoanRequest {
            club_id: 1,
            end: "2001-08-15",
            wage_share,
            allow_cup_matches: true,
            allow_parent_matches: true,
        }),
        ..profile(abilities, None, None, None, ["João", "", ""])
    };
    assert!(save.stage_player_profile(0, loan_profile(1_501)).is_err());
    save.stage_player_profile(0, loan_profile(500)).unwrap();
    let player = save.player(0).unwrap();
    let pending_loan = save.pending_new_loan(player).unwrap();
    assert!(pending_loan.allow_cup_matches && pending_loan.allow_parent_matches);
    let page = save.career_history(player, 0, 7);
    let league = &page.items[1];
    let old = &page.items[6];
    save.stage_career_history(
        0,
        &[
            (
                league.id,
                cm_save::CareerStats {
                    goals: 3,
                    ..league.original
                },
            ),
            (
                old.id,
                cm_save::CareerStats {
                    goals: 1,
                    ..old.original
                },
            ),
        ],
    )
    .unwrap();
    let other_player = save.player(1).unwrap();
    let page = save.career_history(other_player, 0, 6);
    let empty = &page.items[0];
    save.stage_career_history(
        1,
        &[(
            empty.id,
            cm_save::CareerStats {
                starts: 1,
                ..empty.original
            },
        )],
    )
    .unwrap();
    let other = save.player(1).unwrap().abilities;
    save.stage_player_profile(
        1,
        profile(
            other,
            None,
            Some(TransferRequest {
                club_id: 0,
                ..request
            }),
            None,
            ["", "", ""],
        ),
    )
    .unwrap();
    let loan_copy = dir.0.join("loan.sav");
    save.export(&loan_copy).unwrap();
    let reopened = Session::open(&loan_copy).unwrap();
    let player = reopened.player(0).unwrap();
    assert_eq!(player.club_id, Some(1));
    assert_eq!(reopened.contract_club(player), Some("Origem"));
    assert_eq!(reopened.contract_terms(player).unwrap().0.wage, 1_500);
    let loan = reopened.loan_contract(player).unwrap();
    assert_eq!(
        (loan.ends_on.as_str(), loan.wage_share),
        ("2001-08-15", Some(500))
    );
    assert!(loan.allow_cup_matches && loan.allow_parent_matches);
    assert_eq!(
        reopened
            .future_transfer(reopened.player(1).unwrap())
            .unwrap()
            .club,
        "Origem"
    );
    let actual = fs::read(&loan_copy).unwrap();
    let new_index = Index::open(&loan_copy).unwrap();
    let read_block = |name| {
        let block = new_index.block(name).unwrap();
        &actual[block.offset as usize..][..block.size as usize]
    };
    let history_copy = read_block("player stats history.tmp");
    let staff_copy = read_block("staff.dat");
    assert_eq!(staff_copy[94], 5);
    assert_eq!(staff_copy[110 + 94], 9);
    assert_eq!(staff_copy[109], 0x10);
    assert_eq!(staff_copy[110 + 109], 8);
    assert_eq!(history_copy.len(), 3 * 47);
    assert_eq!(history_copy[8], 1);
    for (offset, category) in [(47, 2), (94, 6)] {
        let row = &history_copy[offset..][..47];
        assert_eq!(&row[..2], &2001_u16.to_le_bytes());
        assert_eq!(&row[2..6], &0_i32.to_le_bytes());
        assert_eq!(&row[6..9], &[2, 1, 3]);
        assert_eq!(&row[20..24], &[20, 0, 45, 0]);
        assert_eq!(&row[38..42], &(-1_i32).to_le_bytes());
        assert_eq!(row[42], (category << 3) | 1);
    }
    let active_copy = read_block("player stats.dat");
    assert_eq!(&active_copy[8..72], &[0; 64]);
    assert_eq!(active_copy[72], 1);
    assert_eq!(&active_copy[140..144], &[0; 4]);
    assert!(active_copy.ends_with(b"opaque stats tail"));
    assert_eq!(read_block("training.dat"), training);
    // The inserted future transfer precedes the club table in the relocated block.
    assert_eq!(
        read_block("transfer.dat")[destination_loan_count + 69 + 12],
        4
    );
    let clubs = new_index.block("club.dat").unwrap().offset as usize;
    assert_eq!(&actual[clubs + 215..clubs + 219], &0_i32.to_le_bytes());
    assert_eq!(
        &actual[clubs + 581 + 219..clubs + 581 + 223],
        &0_i32.to_le_bytes()
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);

    let closed_window_source = dir.0.join("closed-window-source.sav");
    let closed_window_copy = dir.0.join("closed-window-copy.sav");
    let layout = Index::open(&source).unwrap();
    let general = layout.block("general.dat").unwrap().offset as usize;
    let contracts = layout.block("contract.dat").unwrap().offset as usize;
    let mut closed_window = bytes.clone();
    put_text(&mut closed_window, general + 2004, b"3.9.68");
    put32(&mut closed_window, general + 3944, (2002 << 16) | 141);
    put32(&mut closed_window, contracts + 8 + 45, (2002 << 16) | 180);
    fs::write(&closed_window_source, &closed_window).unwrap();
    let mut session = Session::open(&closed_window_source).unwrap();
    let loan = session.stage_player_profile(
        0,
        ProfileEdit {
            new_loan: Some(NewLoanRequest {
                club_id: 1,
                end: "2002-06-15",
                wage_share: 500,
                allow_cup_matches: false,
                allow_parent_matches: false,
            }),
            ..profile(abilities, None, None, None, ["João", "", ""])
        },
    );
    let error = loan.unwrap_err();
    assert_eq!(error.field(), Some("new-loan-club"));
    assert_eq!(
        error.to_string(),
        "A janela de empréstimos na Inglaterra está fechada na data da carreira."
    );
    session
        .stage_player_profile(
            0,
            profile(
                abilities,
                None,
                Some(TransferRequest {
                    date: "2002-05-23",
                    ..request
                }),
                None,
                ["João", "", ""],
            ),
        )
        .unwrap();
    session.export(&closed_window_copy).unwrap();
    assert_eq!(fs::read(&closed_window_source).unwrap(), closed_window);
    let reopened = Session::open(&closed_window_copy).unwrap();
    let player = reopened.player(0).unwrap();
    assert_eq!(player.club_id, Some(0));
    let deal = reopened.future_transfer(player).unwrap();
    assert_eq!((deal.club, deal.date.as_str()), ("Destino", "2002-05-23"));

    let international_source = dir.0.join("international-source.sav");
    let international_copy = dir.0.join("international-copy.sav");
    let layout = Index::open(&source).unwrap();
    let mut international_bytes = bytes;
    let destination_country = layout.block("club.dat").unwrap().offset as usize + 581 + 83;
    put32(&mut international_bytes, destination_country, 1);
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    let invalid = session
        .stage_player_profile(0, loan_profile(500))
        .unwrap_err();
    assert_eq!(invalid.field(), Some("new-loan-club"));
    assert!(session.changed_players().next().is_none());
    session
        .stage_player_profile(
            0,
            ProfileEdit {
                nationalities: ["Inglaterra", "Franca"],
                ..loan_profile(500)
            },
        )
        .unwrap();
    assert!(session.undo_field(0, "nation:1").is_err());
    let player = session.player(0).unwrap();
    assert!(session.pending_new_loan(player).is_some());
    assert_eq!(
        session.pending_identity(player).unwrap().nationalities,
        ["Inglaterra", "Franca"]
    );
    drop(session);

    let secondary_nation = layout.block("staff.dat").unwrap().offset as usize + 30;
    put32(&mut international_bytes, secondary_nation, 1);
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    session
        .stage_player_profile(
            0,
            ProfileEdit {
                nationalities: ["Inglaterra", "Franca"],
                ..loan_profile(500)
            },
        )
        .unwrap();
    session.export(&international_copy).unwrap();
    drop(session);
    let session = Session::open(&international_copy).unwrap();
    let player = session.player(0).unwrap();
    assert_eq!(player.club_id, Some(1));
    assert_eq!(session.contract_club(player), Some("Origem"));
    assert_eq!(session.loan_contract(player).unwrap().wage_share, Some(500));
    assert_eq!(
        fs::read(&international_source).unwrap(),
        international_bytes
    );

    drop(session);
    let argentina = layout.block("nation.dat").unwrap().offset as usize + 290;
    put32(&mut international_bytes, secondary_nation, -1);
    international_bytes[argentina + 4..argentina + 54].fill(0);
    put_text(&mut international_bytes, argentina + 4, b"Argentina");
    put_text(&mut international_bytes, argentina + 83, b"ARG");
    let foreign_profile = || ProfileEdit {
        nationalities: ["Inglaterra", ""],
        ..loan_profile(500)
    };
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    assert_eq!(
        session
            .stage_player_profile(0, foreign_profile())
            .unwrap_err()
            .field(),
        Some("new-loan-club")
    );
    drop(session);

    international_bytes[argentina + 284] = 2;
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    session
        .stage_player_profile(
            0,
            ProfileEdit {
                birth_date: "1980-02-29",
                nationalities: ["Inglaterra", "Argentina"],
                ..foreign_profile()
            },
        )
        .unwrap();
    session.undo_field(0, "nations").unwrap();
    session.undo_field(0, "birth").unwrap();
    assert!(
        session
            .pending_identity(session.player(0).unwrap())
            .is_none()
    );
    let foreign_copy = dir.0.join("foreign-loan.sav");
    session.export(&foreign_copy).unwrap();
    let reopened = Session::open(&foreign_copy).unwrap();
    let player = reopened.player(0).unwrap();
    assert_eq!(player.club_id, Some(1));
    assert_eq!(reopened.contract_club(player), Some("Origem"));
    assert_eq!(reopened.identity(player).nationalities, ["Inglaterra", ""]);
    assert_eq!(
        reopened.loan_contract(player).unwrap().wage_share,
        Some(500)
    );
    assert_eq!(
        fs::read(&international_source).unwrap(),
        international_bytes
    );
    drop(reopened);
    drop(session);

    let france = argentina - 290;
    international_bytes[france + 4..france + 54].fill(0);
    put_text(&mut international_bytes, france + 4, b"Franca");
    put_text(&mut international_bytes, france + 83, b"FRA");
    international_bytes[argentina + 4..argentina + 54].fill(0);
    put_text(&mut international_bytes, argentina + 4, b"Inglaterra");
    put_text(&mut international_bytes, argentina + 83, b"ENG");
    international_bytes[argentina + 118] = 14;
    let french_profile = || ProfileEdit {
        nationalities: ["Franca", ""],
        ..loan_profile(500)
    };
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    assert_eq!(
        session
            .stage_player_profile(0, french_profile())
            .unwrap_err()
            .field(),
        Some("new-loan-club")
    );
    drop(session);

    international_bytes[france + 127] = 2;
    fs::write(&international_source, &international_bytes).unwrap();
    let mut session = Session::open(&international_source).unwrap();
    session
        .stage_player_profile(
            0,
            ProfileEdit {
                nationalities: ["Franca", "Inglaterra"],
                ..french_profile()
            },
        )
        .unwrap();
    session.undo_field(0, "nation:1").unwrap();
    let english_copy = dir.0.join("english-loan.sav");
    session.export(&english_copy).unwrap();
    let reopened = Session::open(&english_copy).unwrap();
    let player = reopened.player(0).unwrap();
    assert_eq!(player.club_id, Some(1));
    assert_eq!(reopened.identity(player).nationalities, ["Franca", ""]);
    assert_eq!(
        fs::read(&international_source).unwrap(),
        international_bytes
    );
    drop(reopened);
    drop(session);

    international_bytes[france + 127] = 0;
    put32(&mut international_bytes, destination_country - 581, 1);
    let transfer_block = layout.block("transfer.dat").unwrap();
    let transfer_start = transfer_block.offset as usize;
    let transfer_end = transfer_start + transfer_block.size as usize;
    let staff_flags = transfer_start + 16 + 300 + 10 + 72 + 18 + 12;
    let permit_count = transfer_end - 6;
    let mut permit_row = [0; 14];
    put32(&mut permit_row, 10, 1);
    let permit_source = dir.0.join("permit-source.sav");
    let permit_copy = dir.0.join("permit-loan.sav");
    let mut permit_bytes = Vec::new();
    for (flag, nation, allowed) in [(0, 1, false), (0x20, 0, false), (0x20, 1, true)] {
        international_bytes[staff_flags] = flag;
        put32(&mut permit_row, 10, nation);
        let mut permit_transfer = international_bytes[transfer_start..permit_count].to_vec();
        permit_transfer.extend_from_slice(&1_i32.to_le_bytes());
        permit_transfer.extend_from_slice(&permit_row);
        permit_transfer.extend_from_slice(&international_bytes[permit_count + 4..transfer_end]);
        let mut permit_blocks: Vec<_> = layout
            .blocks()
            .filter(|(name, _)| *name != "transfer.dat")
            .map(|(name, block)| {
                let start = block.offset as usize;
                (name, &international_bytes[start..][..block.size as usize])
            })
            .collect();
        permit_blocks.push(("transfer.dat", &permit_transfer));
        permit_bytes = container(&permit_blocks);
        fs::write(&permit_source, &permit_bytes).unwrap();
        let mut session = Session::open(&permit_source).unwrap();
        let result = session.stage_player_profile(0, french_profile());
        if allowed {
            result.unwrap();
            session
                .stage_player_profile(
                    0,
                    ProfileEdit {
                        nationalities: ["Franca", "Inglaterra"],
                        ..french_profile()
                    },
                )
                .unwrap();
            session.undo_field(0, "nation:1").unwrap();
            session.export(&permit_copy).unwrap();
        } else {
            assert_eq!(result.unwrap_err().field(), Some("new-loan-club"));
        }
    }
    let reopened = Session::open(&permit_copy).unwrap();
    assert_eq!(reopened.player(0).unwrap().club_id, Some(1));
    let copy = fs::read(&permit_copy).unwrap();
    let original = Index::open(&permit_source)
        .unwrap()
        .block("transfer.dat")
        .unwrap();
    let exported = Index::open(&permit_copy)
        .unwrap()
        .block("transfer.dat")
        .unwrap();
    let mut expected = permit_bytes[original.offset as usize..][..original.size as usize].to_vec();
    expected[destination_loan_count] = 4;
    assert_eq!(
        expected,
        copy[exported.offset as usize..][..exported.size as usize]
    );
    assert_eq!(fs::read(&permit_source).unwrap(), permit_bytes);
    drop(reopened);

    let permit_index = Index::open(&permit_source).unwrap();
    let summary = permit_index.block("general.dat").unwrap().offset as usize + 2004;
    let mut competition = [0; 107];
    put_text(&mut competition, 4, b"English Premier Division");
    let quota_source = dir.0.join("permit-source.sav");
    let club = permit_index.block("club.dat").unwrap().offset as usize;
    let count = original.offset as usize + destination_loan_count;
    for (version, origin_division, used, rejection) in [
        (&b"3.9.68"[..], 0, 3, Some("primeira divisão")),
        (b"3.9.68", -1, 4, None),
        (b"3.9.68", -1, 5, Some("temporada")),
        (b"26/27 V1.1", 0, 8, None),
        (b"26/27 V1.1", 0, 9, Some("temporada")),
        (b"outro patch", 0, 9, None),
    ] {
        permit_bytes[summary..summary + 20].fill(0);
        put_text(&mut permit_bytes, summary, version);
        put32(&mut permit_bytes, club + 87, origin_division);
        permit_bytes[count] = used;
        let mut blocks: Vec<_> = permit_index
            .blocks()
            .map(|(name, block)| {
                let start = block.offset as usize;
                (name, &permit_bytes[start..][..block.size as usize])
            })
            .collect();
        blocks.push(("club_comp.dat", &competition));
        fs::write(&quota_source, container(&blocks)).unwrap();
        let mut session = Session::open(&quota_source).unwrap();
        let result = session.stage_player_profile(0, french_profile());
        if let Some(message) = rejection {
            let error = result.unwrap_err();
            assert_eq!(error.field(), Some("new-loan-club"));
            assert!(error.to_string().contains(message), "{error}");
            assert!(session.changed_players().next().is_none());
        } else {
            result.unwrap();
        }
    }
}

#[test]
fn uses_indexed_parent_and_loan_contracts_even_when_a_club_has_another_record() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut clubs = vec![0; 581 * 2];
    let club = index.block("club.dat").unwrap().offset as usize;
    clubs[..581].copy_from_slice(&base[club..club + 581]);
    put32(&mut clubs, 581, 99);
    put_text(&mut clubs, 585, b"Clube de origem");
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, block)| {
            let start = block.offset as usize;
            (name, &base[start..start + block.size as usize])
        })
        .collect();
    let mut general = vec![0; 4007 + 79 * 3];
    put32(&mut general, 3944, (2001 << 16) | 194);
    put32(&mut general, 4003, 3);
    put32(&mut general, 4011, 1);
    for offset in [4007 + 79, 4007 + 158] {
        put32(&mut general, offset, -1);
        put32(&mut general, offset + 4, -1);
    }
    let mut contracts = [0; 8 + 3 * 80];
    put32(&mut contracts, 4, 3);
    for (index, (team, flags, shirt)) in [(99, 2, -7_i8), (88, 6, -49), (88, 6, -25)]
        .into_iter()
        .enumerate()
    {
        let row = &mut contracts[8 + index * 80..][..80];
        put32(row, 4, team);
        put32(row, 12, 1_500);
        put32(row, 33, 400_000);
        row[28] = 1;
        put32(row, 37, (2001 << 16) | 181);
        put32(row, 45, (2001 << 16) | 303);
        row[53] = flags;
        row[58] = shirt as u8;
        put32(row, 74, -1);
        row[78] = 4;
        row[79] = 0x2A;
    }
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general[..]),
        ("contract.dat", &contracts[..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();

    let mut session = Session::open(&source).unwrap();
    let player = session.player(121).unwrap();
    assert_eq!(session.contract_club(player), Some("Clube de origem"));
    assert_eq!(session.squad_state(player).shirt_number, Some(49));
    let loan = session.loan_contract(player).unwrap();
    assert!(loan.editable);
    assert_eq!(loan.ends_on, "2001-10-31");
    let mut contract = session.contract_terms(player).unwrap().0;
    contract.wage = 2_300;
    contract.release_fee = 500_000;
    let abilities = player.abilities;
    let stage = |session: &mut Session, end, recall| {
        session.stage_player_profile(
            121,
            ProfileEdit {
                abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: None,
                suspensions: None,
                contract: Some(contract.clone()),
                trial_end: None,
                loan_end: end,
                loan_recall: recall,
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    stage(&mut session, Some("2001-07-16"), false).unwrap();
    assert!(stage(&mut session, Some("2001-07-14"), false).is_err());
    assert!(stage(&mut session, Some("2001-11-01"), false).is_err());
    session.export(&copy).unwrap();
    let index = Index::open(&source).unwrap();
    let start = index.block("contract.dat").unwrap().offset as usize + 8;
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let mut expected = bytes;
    put32(&mut expected, start + 12, 2_300);
    put32(&mut expected, start + 33, 500_000);
    put32(&mut expected, start + 80 + 45, (2001 << 16) | 196);
    assert_eq!(fs::read(&copy).unwrap(), expected);

    assert!(stage(&mut session, Some("2001-07-18"), true).is_err());
    stage(&mut session, None, true).unwrap();
    let pending = session.loan_contract(session.player(121).unwrap()).unwrap();
    assert!(pending.pending_return);
    assert_eq!(pending.pending_end.as_deref(), Some("2001-07-15"));
    let recall = dir.0.join("recall.sav");
    session.export(&recall).unwrap();
    put32(&mut expected, start + 80 + 45, (2001 << 16) | 195);
    expected[start + 80 + 53] = 7;
    assert_eq!(fs::read(&recall).unwrap(), expected);
    let mut reopened = Session::open(&recall).unwrap();
    let player = reopened.player(121).unwrap();
    let loan = reopened.loan_contract(player).unwrap();
    assert!(loan.return_scheduled);
    assert!(!loan.editable);
    assert_eq!(reopened.squad_state(player).shirt_number, Some(49));
    assert!(stage(&mut reopened, None, true).is_err());
}

#[test]
fn edits_suspension_terms_without_changing_matches_served_or_other_players() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let start = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut base, start + 110, 1);
    put32(&mut base, start + 220, 2);
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let offset = block.offset as usize;
            (name, &base[offset..offset + block.size as usize])
        })
        .collect();
    let mut discipline = vec![0xff; 29 * 3];
    discipline[0] = 0;
    put32(&mut discipline, 1, 0);
    discipline[5] = 51;
    put32(&mut discipline, 6, 1);
    discipline[29] = 51;
    put32(&mut discipline, 30, 0);
    for entries in [&[(0, 0)][..], &[(1, 2), (0, 1)][..]] {
        discipline.extend((entries.len() as u32).to_le_bytes());
        for &(owner, ban) in entries {
            let mut record = [0; 14];
            put32(&mut record, 0, owner);
            put_text(&mut record, 6, &i16::to_le_bytes(ban));
            discipline.extend(record);
        }
        discipline.extend([0; 2]);
    }
    discipline.extend(3_u16.to_le_bytes());
    let ban_offset = discipline.len();
    for (authority, matches, served, days) in [(0, 3, 1, -1_i16), (51, 255, 0, 8), (51, 2, 0, -1)] {
        let mut row = [0; 20];
        row[0] = matches;
        row[1] = served;
        put_text(&mut row, 2, &days.to_le_bytes());
        put32(&mut row, 4, 2001 << 16);
        row[12..16].fill(255);
        row[12] = authority;
        discipline.extend(row);
    }
    discipline.extend([0; 4]);
    blocks.push(("discipline.dat", &discipline));
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    let player = session.player(121).unwrap();
    let initial: Vec<_> = session.suspensions(player).collect();
    assert_eq!(initial.len(), 2);
    assert_eq!(initial[0].authorities, [0]);
    assert_eq!(
        (
            initial[0].by_matches,
            initial[0].original,
            initial[0].served
        ),
        (true, 3, 1)
    );
    assert_eq!((initial[1].by_matches, initial[1].original), (false, 8));
    assert_eq!(initial[1].starts_on, "2001-01-01");
    let abilities = player.abilities;
    let stage = |session: &mut Session, changes: &[(u16, u16)]| {
        session.stage_player_profile(
            121,
            ProfileEdit {
                abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: None,
                suspensions: Some(changes),
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    stage(&mut session, &[(0, 5), (1, 6)]).unwrap();
    assert!(stage(&mut session, &[(0, 1)]).is_err());
    assert!(stage(&mut session, &[(2, 4)]).is_err());
    assert!(stage(&mut session, &[(0, 4), (0, 5)]).is_err());
    assert_eq!(session.changed_players().count(), 1);
    session.export(&copy).unwrap();
    let reloaded = Session::open(&copy).unwrap();
    let changes: Vec<_> = reloaded
        .suspensions(reloaded.player(121).unwrap())
        .map(|item| item.original)
        .collect();
    assert_eq!(changes, [5, 6]);
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let index = Index::open(&source).unwrap();
    let start = index.block("discipline.dat").unwrap().offset as usize + ban_offset;
    let mut expected = bytes;
    expected[start] = 5;
    put_text(&mut expected, start + 22, &6_i16.to_le_bytes());
    assert_eq!(fs::read(&copy).unwrap(), expected);
}

#[test]
fn squad_and_contract_export_preserves_unrelated_bytes() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut base, staff + 110, 1);
    put32(&mut base, staff + 220, 2);
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let start = block.offset as usize;
            (name, &base[start..start + block.size as usize])
        })
        .collect();

    let mut fitness = [0; 31 * 3 + 4 + 48 + 10];
    for row in fitness[..31 * 3].as_chunks_mut::<31>().0 {
        put32(row, 0, 2001 << 16);
        put32(row, 4, 0);
        put_text(row, 8, &9000_i16.to_le_bytes());
        put_text(row, 10, &(-1_i16).to_le_bytes());
        put32(row, 14, -1);
    }
    put32(&mut fitness, 14, 0);
    put32(&mut fitness, 31 * 3, 1);
    let injury = &mut fitness[31 * 3 + 4..][..48];
    injury[0] = 26;
    put32(injury, 32, 2001 << 16);
    put_text(injury, 40, &[30, 0, 20, 0, 26, 0, 16, 0]);
    let mut contract = [0xC3; 8 + 21 + 80 + 1];
    put32(&mut contract, 0, 1);
    put32(&mut contract, 4, -1);
    put32(&mut contract, 25, 1);
    let record = &mut contract[29..109];
    put32(record, 0, 0);
    put32(record, 4, 88);
    put32(record, 12, 16_000);
    record[53] = 2;
    record[58] = (-7_i8) as u8;
    record[78] = 4;
    record[79] = 0xAA;
    blocks.extend([
        ("injury.dat", &fitness[..]),
        ("contract.dat", &contract[..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();

    let mut session = Session::open(&source).unwrap();
    let player = session.player(121).unwrap();
    let original = SquadState {
        morale: 0,
        fitness: Some(9000),
        match_fitness: Some(-1),
        shirt_number: Some(7),
        squad_status: Some(2),
        transfer_status: Some(0),
        injury: Some(InjuryRecovery {
            full_days: 26,
            light_days: 16,
        }),
    };
    assert_eq!(session.squad_state(player), original);
    let abilities = player.abilities;
    let mut terms = session.contract_terms(player).unwrap().0;
    terms.wage = 25_000;
    let stage = |session: &mut Session, squad_state| {
        session.stage_player_profile(
            121,
            ProfileEdit {
                abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: Some(squad_state),
                suspensions: None,
                contract: Some(terms.clone()),
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    let edited = SquadState {
        morale: 20,
        fitness: Some(8000),
        shirt_number: Some(49),
        squad_status: Some(7),
        transfer_status: Some(2),
        injury: Some(InjuryRecovery {
            full_days: 3,
            light_days: 2,
        }),
        ..original
    };
    stage(&mut session, edited).unwrap();
    assert!(
        stage(
            &mut session,
            SquadState {
                shirt_number: Some(51),
                ..edited
            }
        )
        .is_err()
    );
    assert_eq!(
        session.pending_squad_state(session.player(121).unwrap()),
        Some(edited)
    );
    assert!(
        stage(
            &mut session,
            SquadState {
                injury: Some(InjuryRecovery {
                    full_days: 3,
                    light_days: 4
                }),
                ..edited
            }
        )
        .is_err()
    );
    assert_eq!(session.changed_players().count(), 1);
    session.export(&copy).unwrap();
    let reloaded = Session::open(&copy).unwrap();
    assert_eq!(reloaded.squad_state(reloaded.player(121).unwrap()), edited);
    assert_eq!(
        reloaded
            .contract_terms(reloaded.player(121).unwrap())
            .unwrap()
            .0,
        terms
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);

    let mut expected = bytes;
    let index = Index::open(&source).unwrap();
    let player_start = index.block("player.dat").unwrap().offset as usize;
    let injury_start = index.block("injury.dat").unwrap().offset as usize;
    let contract_start = index.block("contract.dat").unwrap().offset as usize + 29;
    expected[player_start + 69] = 20;
    put_text(&mut expected, injury_start + 8, &8000_i16.to_le_bytes());
    put_text(
        &mut expected,
        injury_start + 31 * 3 + 4 + 40,
        &[7, 0, 6, 0, 3, 0, 2, 0],
    );
    expected[contract_start + 58] = (-49_i8) as u8;
    put32(&mut expected, contract_start + 12, 25_000);
    expected[contract_start + 78] = 6;
    expected[contract_start + 79] = 0xFA;
    assert_eq!(fs::read(&copy).unwrap(), expected);
}

#[test]
fn rejects_incomplete_or_incompatible_indices() {
    assert!(Index::read(Cursor::new([3, 0, 0]), 3).is_err());
    let mut compact = [0; 12];
    compact[0] = 4;
    assert!(matches!(
        Index::read(Cursor::new(compact), 12),
        Err(Error::Compressed)
    ));
    compact[0] = 6;
    assert!(matches!(
        Index::read(Cursor::new(compact), 12),
        Err(Error::Invalid(_))
    ));
    let mut overflow_offset = fixture();
    put32(&mut overflow_offset, 12, -1);
    assert!(Index::read(Cursor::new(&overflow_offset), overflow_offset.len() as u64).is_err());
    let mut truncated_index = fixture();
    put32(&mut truncated_index, 8, 10000);
    assert!(Index::read(Cursor::new(&truncated_index), truncated_index.len() as u64).is_err());
    let mut overlapping = fixture();
    let first_offset = overlapping[12..16].to_vec();
    put_text(&mut overlapping, 12 + 268, &first_offset);
    assert!(Index::read(Cursor::new(&overlapping), overlapping.len() as u64).is_err());
}

#[test]
fn reads_clubs_and_links_players_even_with_missing_references() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    fs::write(&path, fixture()).unwrap();
    let session = Session::open(&path).unwrap();
    let clubs = session.clubs("ATLETICO clube", 0, 1);
    assert_eq!(clubs.items[0].name, "Atlético Clube");
    let roster = session.players("joao", Some(88), 0, 1);
    assert_eq!(roster.total, 1);
    assert_eq!(roster.items[0].name, "João");
    assert_eq!(session.players("", None, 1, 1).total, 2);
    assert_eq!(session.players("inexistente", None, 0, 1).total, 0);
    assert_eq!(session.player(322).unwrap().name, "Jogador #322");
    assert_eq!(session.player(322).unwrap().club_id, None);
    assert!(session.player(910).is_err());
}

#[test]
fn rejects_blocks_with_incompatible_record_sizes() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut data = fixture();
    put32(&mut data, 12 + 2 * 268 + 4, 139);
    fs::write(&path, data).unwrap();
    assert!(matches!(Session::open(&path), Err(Error::Invalid(_))));
}

#[test]
fn keeps_ambiguous_player_records_read_only() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut data = fixture();
    let third_staff = 12 + 7 * 268 + 581 + 220;
    put32(&mut data, third_staff + 57, 88);
    put32(&mut data, third_staff + 97, 322);
    fs::write(&path, data).unwrap();
    let mut session = Session::open(&path).unwrap();
    let player = session.player(322).unwrap();
    assert_eq!(player.club_id, Some(88));
    assert!(!player.editable);
    assert!(session.stage(322, Abilities { ca: 80, pa: 85 }).is_err());
}

#[test]
fn exports_only_edited_bytes_and_keeps_changes_on_failure() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let bytes = fixture();
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    session.stage(121, Abilities { ca: 140, pa: 191 }).unwrap();
    session.stage(322, Abilities { ca: 1, pa: -6 }).unwrap();
    assert!(session.stage(121, Abilities { ca: 201, pa: 200 }).is_err());
    assert!(session.stage(121, Abilities { ca: 140, pa: -1 }).is_err());
    assert!(matches!(
        session.export(&path),
        Err(Error::DestinationExists)
    ));
    assert!(
        session
            .export(&dir.0.join("missing").join("copy.sav"))
            .is_err()
    );
    assert_eq!(session.changes().len(), 2);
    session.export(&copy).unwrap();
    assert!(session.changes().is_empty());
    let output = Session::open(&copy).unwrap();
    assert_eq!(
        output.player(121).unwrap().abilities,
        Abilities { ca: 140, pa: 191 }
    );
    assert_eq!(
        output.player(322).unwrap().abilities,
        Abilities { ca: 1, pa: -6 }
    );
    let mut expected = bytes.clone();
    let first_player = 12 + 7 * 268 + 581 + 330;
    put_text(&mut expected, first_player + 5, &[140, 0, 191, 0]);
    put_text(&mut expected, first_player + 75, &[1, 0]);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read(&copy).unwrap(), expected);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 2);
}

#[test]
fn reverting_edits_leaves_nothing_to_export() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    fs::write(&path, fixture()).unwrap();
    let mut session = Session::open(&path).unwrap();
    let original = session.player(121).unwrap().abilities;
    session.stage(121, Abilities { ca: 140, pa: 190 }).unwrap();
    session.stage(121, original).unwrap();
    let copy = dir.0.join("copy.sav");
    assert!(session.changes().is_empty());
    assert!(session.export(&copy).is_err());
    assert!(!copy.exists());
}

#[test]
fn changes_only_the_selected_players_name_references() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut bytes = fixture();
    let staff = 12 + 7 * 268 + 581;
    put32(&mut bytes, staff + 12, 1);
    put32(&mut bytes, staff + 110 + 4, 0);
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let abilities = session.player(121).unwrap().abilities;
    assert_eq!(
        session.name_matches(0, "LUIS", 0, 1).unwrap().items,
        ["Luís"]
    );
    assert_eq!(session.name_matches(0, "", 1, 1).unwrap().items, ["Luís"]);
    session
        .stage_profile(121, abilities, ["Luís", "", ""])
        .unwrap();
    assert!(
        session
            .stage_profile(121, abilities, ["Novo", "", ""])
            .is_err()
    );
    assert!(
        session
            .stage_profile(121, Abilities { ca: 201, pa: 180 }, ["João", "", ""])
            .is_err()
    );
    assert_eq!(
        session.changed_players().map(|p| p.id).collect::<Vec<_>>(),
        [121]
    );
    assert_eq!(
        session.pending_names(session.player(121).unwrap()),
        Some(["Luís", "", ""])
    );
    session.export(&copy).unwrap();
    let output = Session::open(&copy).unwrap();
    assert_eq!(output.player(121).unwrap().name, "Luís");
    assert_eq!(output.player(322).unwrap().name, "João");
    assert_eq!(fs::read(&path).unwrap(), bytes);
    put32(&mut bytes, staff + 4, 1);
    put32(&mut bytes, staff + 12, 0);
    assert_eq!(fs::read(&copy).unwrap(), bytes);
}

#[test]
fn appends_new_first_names_without_changing_existing_rows() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut database = [0; 209];
    put_text(&mut database, 142, b"first_names.dat");
    put32(&mut database, 197, 2);
    let bytes = fixture_with_index(Some(&database));
    fs::write(&path, &bytes).unwrap();
    let index = Index::open(&path).unwrap();
    let mut expected = bytes.clone();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    let table = index.block("first_names.dat").unwrap();
    let db = index.block("index.dat").unwrap().offset as usize;
    let mut session = Session::open(&path).unwrap();
    assert_eq!(session.supports_new_names(), [true, false, false]);
    let abilities = session.player(121).unwrap().abilities;
    assert!(
        session
            .stage_profile(121, abilities, ["名", "", ""])
            .is_err()
    );
    assert!(
        session
            .stage_profile(121, abilities, [&"A".repeat(50), "", ""])
            .is_err()
    );
    session
        .stage_profile(121, abilities, ["Álvaro", "", ""])
        .unwrap();
    assert_eq!(
        session.pending_names(session.player(121).unwrap()),
        Some(["Álvaro", "", ""])
    );
    session.export(&copy).unwrap();
    let output = Session::open(&copy).unwrap();
    assert_eq!(output.player(121).unwrap().name, "Álvaro");
    assert_eq!(fs::read(&path).unwrap(), bytes);

    put32(&mut expected, staff + 4, 2);
    put32(&mut expected, db + 197, 3);
    let entry = 12 + 3 * 268;
    put32(&mut expected, entry, bytes.len() as i32);
    put32(&mut expected, entry + 4, 180);
    expected.extend_from_slice(&bytes[table.offset as usize..(table.offset + table.size) as usize]);
    let mut row = [0; 60];
    put_text(&mut row, 0, b"\xc1lvaro");
    put32(&mut row, 51, 2);
    put32(&mut row, 55, 77);
    row[59] = 1;
    expected.extend_from_slice(&row);
    assert_eq!(fs::read(&copy).unwrap(), expected);
}

#[test]
fn exports_international_totals_without_changing_call_up_or_other_records() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put_text(&mut bytes, staff + 34, &[54, 10]);
    put32(&mut bytes, staff + 36, 3918);
    put_text(&mut bytes, staff + 110 + 34, &[16, 2]);
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let abilities = session.player(121).unwrap().abilities;
    let profile = |international| ProfileEdit {
        abilities,
        names: ["João", "", ""],
        birth_date: "",
        nationalities: ["#0", "#0"],
        international,
        attributes: &[],
        preferences: None,
        squad_state: None,
        suspensions: None,
        contract: None,
        trial_end: None,
        loan_end: None,
        loan_recall: false,
        new_loan: None,
        release_compensation: None,
        transfer: None,
    };
    let original = InternationalRecord {
        caps: 54,
        goals: 10,
        primary_only: None,
    };
    let after = InternationalRecord {
        caps: 255,
        goals: 10,
        primary_only: None,
    };
    assert_eq!(
        session.international(session.player(121).unwrap()),
        (original, None)
    );
    session
        .stage_player_profile(121, profile(Some(after)))
        .unwrap();
    assert!(
        session
            .stage_player_profile(
                121,
                profile(Some(InternationalRecord {
                    caps: 0,
                    goals: 10,
                    primary_only: None
                }))
            )
            .is_err()
    );
    assert_eq!(
        session.international(session.player(121).unwrap()),
        (original, Some(after))
    );
    let error = session
        .stage_player_profile(
            121,
            profile(Some(InternationalRecord {
                primary_only: Some(true),
                ..after
            })),
        )
        .unwrap_err();
    assert_eq!(error.field(), Some("international-primary-only"));
    assert_eq!(
        session.international(session.player(121).unwrap()),
        (original, Some(after))
    );
    session
        .stage_player_profile(121, profile(Some(original)))
        .unwrap();
    assert!(session.changed_players().next().is_none());
    session
        .stage_player_profile(121, profile(Some(after)))
        .unwrap();
    session.export(&copy).unwrap();
    assert_eq!(fs::read(path).unwrap(), bytes);
    bytes[staff + 34] = after.caps;
    assert_eq!(fs::read(&copy).unwrap(), bytes);
    let reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened.international(reopened.player(121).unwrap()),
        (after, None)
    );
}

#[test]
fn exports_birth_date_and_nationalities_together_without_touching_caps() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let blocks = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut staff = [0; 330];
    let staff_block = blocks.block("staff.dat").unwrap();
    staff.copy_from_slice(&base[staff_block.offset as usize..][..staff_block.size as usize]);
    put_text(&mut staff, 16, &[28, 0, 181, 7, 0, 0, 0, 0, 28, 0]);
    put32(&mut staff, 26, 70);
    put32(&mut staff, 30, 27);
    put_text(&mut staff, 34, &[54, 10]);

    put_text(&mut staff, 110 + 16, &[97, 1, 188, 7, 0, 0, 0, 0, 20, 0]);
    let mut general = [0; 3952];
    put_text(&mut general, 3944, &[194, 0, 209, 7]);
    let mut nations = [0; 3 * 290];
    for (row, (id, label)) in [(27, "Brasil"), (70, "França"), (36, "Canadá")]
        .iter()
        .enumerate()
    {
        put32(&mut nations, row * 290, *id);
        put_text(
            &mut nations,
            row * 290 + 4,
            &label.chars().map(|ch| ch as u8).collect::<Vec<_>>(),
        );
    }
    let mut inputs: Vec<_> = blocks
        .blocks()
        .map(|(name, block)| (name, &base[block.offset as usize..][..block.size as usize]))
        .collect();
    inputs
        .iter_mut()
        .find(|(name, _)| *name == "staff.dat")
        .unwrap()
        .1 = &staff;
    inputs.extend([
        ("general.dat", general.as_slice()),
        ("nation.dat", nations.as_slice()),
    ]);
    let mut bytes = container(&inputs);
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let player = session.player(121).unwrap();
    let abilities = player.abilities;
    assert_eq!(session.current_date().as_deref(), Some("2001-07-14"));
    assert_eq!(
        session
            .identity(session.player(322).unwrap())
            .birth_date
            .as_deref(),
        Some("1980-12-20")
    );
    assert_eq!(
        session.identity(player).birth_date.as_deref(),
        Some("1973-01-29")
    );
    assert_eq!(session.country_matches("canada", 0, 1).items, ["Canadá"]);
    assert!(
        session
            .stage_full_profile(
                121,
                abilities,
                ["João", "", ""],
                "1900-02-29",
                ["Canadá", ""]
            )
            .is_err()
    );
    assert!(
        session
            .stage_full_profile(
                121,
                abilities,
                ["João", "", ""],
                "2002-01-01",
                ["Canadá", ""]
            )
            .is_err()
    );
    session
        .stage_full_profile(
            121,
            abilities,
            ["João", "", ""],
            "1980-02-29",
            ["Canadá", ""],
        )
        .unwrap();
    assert!(
        session
            .stage_full_profile(
                121,
                abilities,
                ["João", "", ""],
                "1980-02-29",
                ["Brasil", "Brasil"]
            )
            .is_err()
    );
    assert!(
        session
            .stage_full_profile(
                121,
                abilities,
                ["João", "", ""],
                "1980-02-29",
                ["Inexistente", ""]
            )
            .is_err()
    );
    assert_eq!(
        session.changed_players().map(|p| p.id).collect::<Vec<_>>(),
        [121]
    );
    assert_eq!(
        session
            .pending_identity(session.player(121).unwrap())
            .unwrap()
            .nationalities,
        ["Canadá", ""]
    );
    session.export(&copy).unwrap();
    let output = Session::open(&copy).unwrap();
    let identity = output.identity(output.player(121).unwrap());
    assert_eq!(identity.birth_date.as_deref(), Some("1980-02-29"));
    assert_eq!(identity.nationalities, ["Canadá", ""]);
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let position = Index::open(&path)
        .unwrap()
        .block("staff.dat")
        .unwrap()
        .offset as usize;
    put_text(
        &mut bytes,
        position + 16,
        &[59, 0, 188, 7, 1, 0, 0, 0, 21, 0],
    );
    put32(&mut bytes, position + 26, 36);
    put32(&mut bytes, position + 30, -1);
    assert_eq!(fs::read(&copy).unwrap(), bytes);
}

#[test]
fn stages_displayed_attributes_with_ability_and_goalkeeper_changes() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut bytes = fixture();
    let blocks = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let record = blocks.block("player.dat").unwrap().offset as usize;
    let staff = blocks.block("staff.dat").unwrap().offset as usize;
    bytes[record + 35] = -45_i8 as u8;
    bytes[record + 36] = -27_i8 as u8;
    bytes[record + 38] = 0;
    bytes[record + 42] = -120_i8 as u8;
    bytes[record + 53] = -2_i8 as u8;
    bytes[record + 55] = -48_i8 as u8;
    bytes[record + 56] = -48_i8 as u8;
    bytes[record + 65] = -128_i8 as u8;
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let stage = |save: &mut Session, fields: &[(&str, i32)]| {
        save.stage_with_attributes(
            121,
            Abilities { ca: 175, pa: 180 },
            ["João", "", ""],
            "",
            ["#0", "#0"],
            fields,
        )
    };
    for (goalkeeper, one_on_ones) in [(13, 7), (14, 18), (19, 18)] {
        stage(&mut session, &[("goalkeeper", goalkeeper)]).unwrap();
        let player = session.player(121).unwrap();
        for (key, expected, raw) in [
            ("crossing", 12, -45),
            ("decisions", 14, -27),
            ("dribbling", 18, 0),
            ("one_on_ones", one_on_ones, -2),
        ] {
            let field = session
                .attributes(player)
                .find(|field| field.key == key)
                .unwrap();
            assert_eq!((field.value, field.raw), (expected, Some(raw)), "{key}");
        }
    }
    stage(
        &mut session,
        &[
            ("handling", 15),
            ("passing", 18),
            ("goalkeeper", 20),
            ("determination", 19),
            ("home_reputation", 10000),
            ("throw_ins", -30),
        ],
    )
    .unwrap();
    assert!(stage(&mut session, &[("home_reputation", 10001)]).is_err());
    assert!(stage(&mut session, &[("passing", 0)]).is_err());
    assert!(stage(&mut session, &[("throw_ins", -126)]).is_err());
    assert!(stage(&mut session, &[("throw_ins", 126)]).is_err());
    assert!(stage(&mut session, &[("passing", 1), ("passing", 19)]).is_err());
    let player = session.player(121).unwrap();
    let fields: Vec<_> = session.attributes(player).collect();
    let find = |key: &str| fields.iter().find(|field| field.key == key).unwrap();
    assert_eq!(
        (find("crossing").value, find("crossing").raw),
        (3, Some(-45))
    );
    assert_eq!(
        (find("decisions").value, find("decisions").raw),
        (14, Some(-27))
    );
    assert_eq!(
        (find("dribbling").value, find("dribbling").raw),
        (8, Some(0))
    );
    assert_eq!(
        (
            find("passing").original,
            find("passing").value,
            find("passing").raw
        ),
        (9, 18, Some(-2))
    );
    assert_eq!(
        (find("handling").value, find("handling").raw),
        (15, Some(-23))
    );
    assert!(!find("penalties").edited);
    assert_ne!(find("penalties").original, find("penalties").value);
    let throw_ins = find("throw_ins");
    assert_eq!(
        (throw_ins.original, throw_ins.value, throw_ins.raw),
        (-128, -30, None)
    );
    assert_eq!((throw_ins.minimum, throw_ins.maximum), (-125, 125));
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&path).unwrap(), bytes);
    bytes[record + 5] = 175;
    put_text(&mut bytes, record + 9, &10000_u16.to_le_bytes());
    bytes[record + 15] = 20;
    bytes[record + 42] = -23_i8 as u8;
    bytes[record + 55] = -2_i8 as u8;
    bytes[record + 65] = -30_i8 as u8;
    bytes[staff + 88] = 19;
    assert_eq!(fs::read(&copy).unwrap(), bytes);
}

#[test]
fn edits_four_preference_lists_without_touching_other_records() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let blocks = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let source = |name| {
        let block = blocks.block(name).unwrap();
        &base[block.offset as usize..][..block.size as usize]
    };
    let mut staff = source("staff.dat").to_vec();
    let mut clubs = source("club.dat").to_vec();
    let mut preferences = [0xff; 104];
    put32(&mut staff, 0, 500);
    put32(&mut staff, 101, 70);
    put32(&mut staff, 110, 501);
    put32(&mut staff, 110 + 101, 71);
    put32(&mut staff, 220, 502);
    put32(&mut staff, 220 + 4, 1);
    put32(&mut staff, 220 + 57, 88);
    staff[220 + 61] = 5;
    put32(&mut staff, 220 + 101, -1);
    put32(&mut clubs, 207, 502);
    let mut second_club = [0; 581];
    put32(&mut second_club, 0, 99);
    put_text(&mut second_club, 4, b"Segundo Clube");
    clubs.extend(second_club);

    put32(&mut preferences, 0, 70);
    put32(&mut preferences, 4, 99);
    put32(&mut preferences, 8, 1234);
    put32(&mut preferences, 16, 99);
    put32(&mut preferences, 20, 88);
    put32(&mut preferences, 40, 501);
    put32(&mut preferences, 52, 71);
    put32(&mut preferences, 52 + 28, 500);
    let save = |staff: &[u8]| {
        let mut data: Vec<_> = blocks
            .blocks()
            .map(|(name, _)| (name, source(name)))
            .collect();
        data.iter_mut()
            .find(|(name, _)| *name == "staff.dat")
            .unwrap()
            .1 = staff;
        data.iter_mut()
            .find(|(name, _)| *name == "club.dat")
            .unwrap()
            .1 = &clubs;
        data.push(("Preferences.dat", &preferences));
        container(&data)
    };
    let mut bytes = save(&staff);
    fs::write(&path, &bytes).unwrap();
    let mut session = Session::open(&path).unwrap();
    let player = session.player(121).unwrap();
    let abilities = player.abilities;
    let view = session.preferences(player).unwrap();
    assert!(view.editable);
    assert_eq!(view.current_club.unwrap().id, 88);
    assert_eq!(view.manager.unwrap().id, 502);
    assert_eq!(view.original[0][1].as_ref().unwrap().name, None);
    let people = session
        .preference_options(2, "Luis atletico", 0, 1)
        .unwrap();
    assert_eq!(people.total, 1);
    assert_eq!(people.items[0].id, 502);
    assert_eq!(
        session.preference_options(1, "CLUBE", 1, 1).unwrap().items[0].id,
        99
    );
    let stage = |save: &mut Session, preferences: PreferenceIds, abilities: Abilities| {
        save.stage_player_profile(
            121,
            ProfileEdit {
                abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: Some(preferences),
                squad_state: None,
                suspensions: None,
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    let changes = [
        [Some(88), Some(1234), None],
        [None, Some(88), None],
        [Some(502), None, None],
        [None; 3],
    ];
    stage(&mut session, changes, abilities).unwrap();
    let mut invalid = changes;
    invalid[0][0] = Some(502);
    assert!(stage(&mut session, invalid, abilities).is_err());
    invalid = changes;
    invalid[2][1] = Some(502);
    assert!(stage(&mut session, invalid, abilities).is_err());
    assert!(stage(&mut session, [[None; 3]; 4], Abilities { ca: 201, pa: 180 }).is_err());
    assert_eq!(
        session.changed_players().map(|p| p.id).collect::<Vec<_>>(),
        [121]
    );
    session.export(&copy).unwrap();
    let reopened = Session::open(&copy).unwrap();
    let output = reopened.preferences(reopened.player(121).unwrap()).unwrap();
    assert_eq!(
        output
            .original
            .map(|slots| slots.map(|target| target.map(|target| target.id))),
        changes
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let position = Index::open(&path)
        .unwrap()
        .block("Preferences.dat")
        .unwrap()
        .offset as usize;
    put32(&mut bytes, position + 4, 88);
    put32(&mut bytes, position + 16, -1);
    put32(&mut bytes, position + 28, 502);
    put32(&mut bytes, position + 40, -1);
    assert_eq!(fs::read(&copy).unwrap(), bytes);

    drop(session);
    put32(&mut staff, 220 + 101, 70);
    fs::write(&path, save(&staff)).unwrap();
    let mut session = Session::open(&path).unwrap();
    assert!(
        !session
            .preferences(session.player(121).unwrap())
            .unwrap()
            .editable
    );
    assert!(stage(&mut session, changes, abilities).is_err());
}
