use cm_save::{
    Abilities, Error, Index, InjuryRecovery, InternationalRecord, LoanOptions, NewLoanRequest,
    NewSuspension, PlayerAffiliation, PlayerContractFilters, PlayerFilters, PlayerOrder,
    PlayerStatRange, PreferenceIds, ProfileEdit, QuickSquadAction, QuickSquadField,
    RecruitmentSelection, ScheduledTransferRequest, Session, SquadState, StaffOrder, StaffSearch,
    TransferConditions, TransferExchangeRequest, TransferKind, TransferRequest,
};
use std::{
    collections::BTreeMap,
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
            "missing.sav",
            "repaired.sav",
            "bad.sav",
            "tsigalko_original.sav",
            "tsigalko_peak.sav",
            "madeira_original.sav",
            "madeira_peak.sav",
            "samba_original.sav",
            "samba_peak.sav",
            "saviola_original.sav",
            "saviola_peak.sav",
            "aimar_original.sav",
            "aimar_peak.sav",
            "kerr_original.sav",
            "kerr_peak.sav",
            "bakircioglu_original.sav",
            "bakircioglu_peak.sav",
            "kallstrom_original.sav",
            "kallstrom_peak.sav",
            "west_original.sav",
            "west_peak.sav",
            "said_original.sav",
            "said_peak.sav",
            "chiotis_original.sav",
            "chiotis_peak.sav",
            "frey_original.sav",
            "frey_peak.sav",
            "copy.sav",
            "occupied.sav",
            "localized.sav",
            "malformed.sav",
            "duplicate-venue.sav",
            "duplicate-copy.sav",
            "recall.sav",
            "loan.sav",
            "closed-window-source.sav",
            "closed-window-copy.sav",
            "scheduled-edited.sav",
            "scheduled-cancelled.sav",
            "stadium-and-honours.sav",
            "exchange.sav",
            "exchange-edited.sav",
            "exchange-cancelled.sav",
            "signings-source.sav",
            "signings.sav",
            "unordered-signings.sav",
            "reordered-signings.sav",
            "international-source.sav",
            "international-copy.sav",
            "foreign-loan.sav",
            "english-loan.sav",
            "permit-source.sav",
            "permit-loan.sav",
            "padded-club-name.sav",
            "duplicate-final.sav",
            "linked.sav",
            "clubs_9cf.cfg",
            "main_b_team_links.cfg",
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
fn squad_concerns_preserve_other_bits_links_and_original() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut base, staff + 110, 1);
    put32(&mut base, staff + 220, 2);
    let mut general = [255; 4007 + 79 * 3];
    put32(&mut general, 4003, 3);
    put32(&mut general, 4007, 0);
    put32(&mut general, 4007 + 59, 1);
    put32(&mut general, 4007 + 75, 1 << 29);
    general[4007 + 44] = 93;
    let mut contracts = [0; 88];
    put32(&mut contracts, 4, 1);
    put32(&mut contracts, 12, 88);
    contracts[8 + 53] = 2;
    put32(&mut contracts, 8 + 64, (1 << 9) | (1 << 20));
    contracts[8 + 68] = 71;
    put32(&mut contracts, 8 + 69, (1 << 29) | 16);
    let pack = |general: &[u8], contracts: &[u8]| {
        let mut blocks: Vec<_> = index
            .blocks()
            .map(|(name, b)| (name, &base[b.offset as usize..(b.offset + b.size) as usize]))
            .collect();
        blocks.extend([("general.dat", general), ("contract.dat", contracts)]);
        container(&blocks)
    };
    let original = pack(&general, &contracts);
    fs::write(&source, &original).unwrap();
    let mut session = Session::open(&source).unwrap();
    assert_eq!(session.concerns(session.player(121).unwrap()).len(), 3);
    session.clear_squad_concerns(88).unwrap();
    session.undo_field(121, "concern:36").unwrap();
    assert!(session.undo_field(121, "concern:64").is_err());
    assert!(session.export(&source).is_err());
    session.export(&copy).unwrap();
    put32(&mut contracts, 8 + 64, 1 << 20);
    put32(&mut contracts, 8 + 69, 16);
    put32(&mut general, 4007 + 59, -1);
    put32(&mut general, 4007 + 75, -1);
    assert_eq!(fs::read(source).unwrap(), original);
    assert_eq!(fs::read(copy).unwrap(), pack(&general, &contracts));
}

#[test]
fn retirement_uses_staff_ids_and_filters_before_paging() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Club");
    let mut general = [0; 4007 + 79 * 18];
    put32(&mut general, 4003, 18);
    put32(&mut general, 3944, 2027 << 16);
    general[4018 + 16 * 79] = 0x9f;
    general[4018 + 15 * 79] = 0x20;
    let mut staff = [0; 110 * 18];
    let mut players = [0; 70 * 18];
    let mut names = [0; 60 * 18];
    for id in 0..18 {
        put32(&mut staff, id * 110, id as i32);
        put32(&mut staff, id * 110 + 4, id as i32);
        put32(&mut staff, id * 110 + 97, 17 - id as i32);
        put32(&mut players, id * 70, id as i32);
        put_text(&mut names, id * 60, format!("Player {id}").as_bytes());
    }
    let mut rows = [0; 4 + 26 * 4 + 7];
    rows[108..].copy_from_slice(b"suffix!");
    put32(&mut rows, 0, 4);
    for (row, id) in rows[4..].chunks_exact_mut(26).zip([17, 16, 15, 14]) {
        put32(row, 0, id);
        put32(row, 16, (2027 << 16) | if id == 14 { 500 } else { 179 });
        put32(row, 8, (2027 << 16) | 30);
        row[24] = if id == 17 { 8 } else { 1 };
        if id == 17 {
            put32(row, 8, (2027 << 16) | 179);
        }
        row[25] = u8::from(id == 16);
    }
    let open = |data: &[u8]| {
        fs::write(
            &path,
            container(&[
                ("club.dat", &club),
                ("nat_club.dat", &[]),
                ("staff.dat", &staff),
                ("player.dat", &players),
                ("first_names.dat", &names),
                ("second_names.dat", &[]),
                ("common_names.dat", &[]),
                ("general.dat", &general),
                ("retire.dat", data),
            ]),
        )
        .unwrap();
        Session::open(&path).unwrap()
    };
    let mut save = open(&rows);
    for (id, key) in ["forecast", "announced", "retired", "unknown", "none"]
        .into_iter()
        .enumerate()
    {
        let player = save.player(id as i32).unwrap();
        assert_eq!(save.retirement(player).0, key);
        let page = save.filter_players(
            "",
            Some(0),
            None,
            PlayerFilters {
                retirement: Some(key),
                ..Default::default()
            },
            0,
            1,
        );
        assert_eq!(page.total, if key == "none" { 14 } else { 1 });
    }
    let plan = save
        .squad_plan(0, "442", cm_save::PlanSection::Development, false, 0)
        .unwrap();
    assert_eq!(plan.retirements, [1, 1]);
    assert_eq!(plan.players[0].retirement.0, "announced");
    assert_eq!(plan.players[1].retirement.1.as_deref(), Some("2027-06-29"));
    let original = fs::read(&path).unwrap();
    assert!(save.stage_retirement(2, "1").is_err());
    assert!(save.stage_retirement(3, "cancel").is_err());
    assert!(save.stage_retirement(0, "2027-01-01").is_err());
    assert!(save.stage_retirement(1, "2027-02-29").is_err());
    assert!(save.stage_squad_retirement(0, 4).is_err());
    assert!(!save.has_pending_changes());
    save.stage_retirement(0, "2028-02-29").unwrap();
    save.stage_squad_retirement(0, 2).unwrap();
    let status = |s: &Session, id| s.retirement(s.player(id).unwrap());
    assert_eq!(status(&save, 0).1.as_deref(), Some("2028-02-29"));
    assert_eq!(status(&save, 1), ("forecast", Some("2029-06-29".into())));
    assert_eq!(
        save.squad_plan(0, "442", cm_save::PlanSection::Development, false, 0)
            .unwrap()
            .retirements,
        [0, 2]
    );
    save.undo_field(1, "retirement").unwrap();
    assert_eq!(status(&save, 1).0, "announced");
    save.stage_retirement(0, "restore").unwrap();
    assert!(!save.has_pending_changes());
    save.stage_squad_retirement(0, 1).unwrap();
    let copy = dir.0.join("copy.sav");
    assert!(save.export(&path).is_err());
    assert_eq!(save.changed_players().count(), 2);
    save.export(&copy).unwrap();
    let reopened = Session::open(&copy).unwrap();
    assert_eq!(
        status(&reopened, 0),
        ("forecast", Some("2028-06-29".into()))
    );
    assert!(reopened.can_edit_retirement(reopened.player(0).unwrap()));
    assert_eq!(status(&reopened, 1), status(&reopened, 0));
    assert!(reopened.can_edit_retirement(reopened.player(1).unwrap()));
    let contents = fs::read(&copy).unwrap();
    let index = Index::open(&copy).unwrap();
    let announcement = index.block("retire.dat").unwrap().offset as usize + 30 + 8;
    assert_eq!(
        &contents[announcement..announcement + 4],
        &((2028_i32 << 16) | 31).to_le_bytes()
    );
    assert_eq!(
        contents[index.block("general.dat").unwrap().offset as usize + 4018 + 16 * 79],
        0x8f
    );
    save.stage_retirement(0, "cancel").unwrap();
    save.stage_retirement(1, "3").unwrap();
    let reduced = dir.0.join("repaired.sav");
    save.export(&reduced).unwrap();
    let reread = Session::open(&reduced).unwrap();
    assert_eq!(status(&reread, 0), ("none", None));
    assert_eq!(status(&reread, 1), ("forecast", Some("2030-06-29".into())));
    let b = Index::open(&reduced).unwrap().block("retire.dat").unwrap();
    assert_eq!(b.size, rows.len() as u64 - 26);
    assert_eq!(
        &fs::read(&reduced).unwrap()[b.offset as usize + 30..(b.offset + b.size) as usize],
        &rows[56..]
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    save.stage_retirement(0, "cancel").unwrap();
    save.stage_retirement(1, "cancel").unwrap();
    let cancelled = dir.0.join("bad.sav");
    save.export(&cancelled).unwrap();
    let cleared = Session::open(&cancelled).unwrap();
    assert_eq!(status(&cleared, 0), ("none", None));
    assert_eq!(status(&cleared, 1), ("none", None));
    let b = Index::open(&cancelled)
        .unwrap()
        .block("retire.dat")
        .unwrap();
    assert_eq!(
        &fs::read(&cancelled).unwrap()[b.offset as usize + 4..(b.offset + b.size) as usize],
        &rows[56..]
    );
    drop(save);
    let mut inconsistent = rows;
    inconsistent[30 + 25] = 0;
    let mut blocked = open(&inconsistent);
    assert!(blocked.stage_squad_retirement(0, 1).is_err());
    assert!(!blocked.has_pending_changes());
    drop(blocked);
    let truncated = open(&rows[..30]);
    assert_eq!(
        truncated.retirement(truncated.player(0).unwrap()).0,
        "unknown"
    );
    assert_eq!(
        truncated.retirement(truncated.player(1).unwrap()).0,
        "announced"
    );
}

#[test]
fn young_defender_can_succeed_only_one_starting_centre_back() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut clubs = [0; 581];
    put_text(&mut clubs, 4, b"Club");
    put32(&mut clubs, 87, -1);
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut staff = [0; 330];
    let mut players = [0; 210];
    let mut names = [0; 180];
    for (i, (year, ca)) in [(1967, 150), (1969, 140), (1980, 110)]
        .into_iter()
        .enumerate()
    {
        let person = &mut staff[i * 110..];
        for offset in [0, 4, 97] {
            put32(person, offset, i as i32);
        }
        for offset in [8, 12] {
            put32(person, offset, -1);
        }
        put32(person, 16, (year << 16) | 194);
        put_text(&mut names, i * 60, format!("Player {i}").as_bytes());
        let player = &mut players[i * 70..];
        put32(player, 0, i as i32);
        put_text(player, 5, &[ca, 0, 180, 0]);
        player[17] = 20;
        player[25] = 20;
    }
    fs::write(
        &source,
        container(&[
            ("club.dat", &clubs),
            ("nat_club.dat", &[]),
            ("staff.dat", &staff),
            ("player.dat", &players),
            ("first_names.dat", &names),
            ("second_names.dat", &[]),
            ("common_names.dat", &[]),
            ("general.dat", &general),
        ]),
    )
    .unwrap();
    let mut save = Session::open(&source).unwrap();
    let contracts = save
        .squad_plan(0, "442", cm_save::PlanSection::Contracts, false, 0)
        .unwrap();
    assert_eq!(contracts.missing_expiries, 3);
    assert_eq!(contracts.missing_wages, 3);
    assert_eq!(contracts.expiring, None);
    let count = |save: &Session| {
        let plan = save
            .squad_plan(0, "442", cm_save::PlanSection::Development, false, 0)
            .unwrap();
        assert!(plan.players.iter().all(|p| p.pa.is_none()));
        plan.players
            .iter()
            .filter(|p| p.successor.as_ref().is_some_and(|s| s.0 == 2))
            .count()
    };
    assert_eq!(count(&save), 1);
    let advice = save
        .squad_plan(0, "442", cm_save::PlanSection::Advice, false, 0)
        .unwrap();
    assert_eq!(
        advice
            .needs
            .iter()
            .filter(|n| n.position == "centreBack" && n.reason == "successor")
            .count(),
        1
    );
    save.stage(2, Abilities { ca: 160, pa: 180 }).unwrap();
    assert_eq!(count(&save), 0);
    save.undo_field(2, "ability:ca").unwrap();
    assert_eq!(count(&save), 1);
}

#[test]
fn recruitment_surfaces_good_value_and_rejects_expensive_or_unsuitable_players() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut clubs = [0; 2 * 581];
    for (id, club) in clubs.chunks_exact_mut(581).enumerate() {
        put32(club, 0, id as i32);
        put_text(club, 4, format!("Club {id}").as_bytes());
        put32(club, 87, -1);
    }
    let mut finance = [0; 2 * 359];
    finance[..8].copy_from_slice(&100_000_i64.to_le_bytes());
    put32(&mut finance, 359 + 8, 1);
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut staff = [0; 8 * 110];
    let mut players = [0; 8 * 70];
    let mut names = [0; 8 * 60];
    let mut contracts = [0; 8 + 8 * 80];
    put32(&mut contracts, 4, 8);
    // On the career date, one day separates players aged 21 and 22.
    for (id, (club, day, side, ca, pa, fee, wage)) in [
        (0, 194, 24, 100, 150, 0, 800),
        (1, 195, 24, 105, 130, 2_000, 100),
        (1, 194, 24, 110, 150, 20_001, 100),
        (1, 195, 23, 110, 150, 100, 100),
        (1, 195, 24, 110, 150, 100, 801),
        (1, 194, 24, 112, 150, 10_000, 500),
        (1, 195, 24, 103, 105, 5_000, 200),
        (1, 194, 24, 80, 140, 100, 100),
    ]
    .into_iter()
    .enumerate()
    {
        let person = &mut staff[id * 110..][..110];
        put32(person, 0, id as i32);
        put32(person, 4, id as i32);
        put32(person, 8, -1);
        put32(person, 12, -1);
        put32(person, 16, (1979 << 16) | day);
        put32(person, 57, club);
        put32(person, 82, fee);
        put32(person, 97, id as i32);
        put_text(&mut names, id * 60, format!("Player {id}").as_bytes());
        let player = &mut players[id * 70..][..70];
        put32(player, 0, id as i32);
        put_text(player, 5, &[ca, 0, pa, 0]);
        player[17] = 20;
        if matches!(id, 1 | 3) {
            player[18] = 17;
        }
        player[side] = if id == 6 { 14 } else { 20 };
        if id == 1 {
            player[19] = 15;
        }
        let contract = &mut contracts[8 + 80 * id..][..80];
        put32(contract, 0, id as i32);
        put32(contract, 4, club);
        put32(contract, 12, wage);
        contract[53] = 2;
    }
    fs::write(
        &source,
        container(&[
            ("club.dat", &clubs),
            ("nat_club.dat", &[]),
            ("finance.dat", &finance),
            ("staff.dat", &staff),
            ("player.dat", &players),
            ("contract.dat", &contracts),
            ("first_names.dat", &names),
            ("second_names.dat", &[]),
            ("common_names.dat", &[]),
            ("general.dat", &general),
        ]),
    )
    .unwrap();
    let mut save = Session::open(&source).unwrap();
    let selection = |show_potential| RecruitmentSelection {
        tactical_slot: None,
        minimum_ca: None,
        maximum_age: None,
        club: Some(0),
        role: Some("defender"),
        side: Some("left"),
        show_potential,
    };
    let depth = save.recruitment_depth(Some(0), "442", false).unwrap();
    assert_eq!(depth.squad_size, 1);
    assert!(depth.issues[0].unknown);
    let available = save.recruitment_depth(Some(0), "442", true).unwrap();
    assert_eq!(available.squad_size, 0);
    assert!(available.rows.iter().all(|row| row.starters.is_empty()));
    assert_eq!(depth.average_age, Some(22.0));
    let depth = depth.rows;
    assert_eq!(depth.iter().map(|row| row.slots).sum::<usize>(), 11);
    assert_eq!(
        depth
            .iter()
            .find(|row| row.position == "leftBack")
            .unwrap()
            .starters[0]
            .name,
        "Player 0"
    );
    let development = |save: &Session, reveal| {
        save.squad_plan(1, "442", cm_save::PlanSection::Development, reveal, 0)
            .unwrap()
    };
    let hidden = development(&save, false);
    assert!(
        hidden
            .players
            .iter()
            .all(|row| row.pa.is_none() && !row.prospect)
    );
    assert_eq!(hidden.ages, [4, 3, 0, 0, 0]);
    let revealed = development(&save, true);
    assert!(
        revealed
            .players
            .iter()
            .any(|row| row.id == 1 && row.prospect)
    );
    assert!(
        !revealed
            .players
            .iter()
            .any(|row| row.id == 6 && row.prospect)
    );
    let advice = save
        .squad_plan(0, "442", cm_save::PlanSection::Advice, false, 0)
        .unwrap();
    assert_eq!(advice.needs[0].reason, "starter");
    assert_eq!(advice.needs[0].minimum_ca, Some(100));
    assert_eq!(advice.needs.last().unwrap().reason, "backup");
    let tactical = |slot| RecruitmentSelection {
        tactical_slot: Some(slot),
        ..selection(false)
    };
    let eligible = save.recruitment_market(tactical("leftBack")).unwrap();
    assert_eq!(
        eligible.bargains.iter().map(|p| p.id).collect::<Vec<_>>(),
        [1, 5]
    );
    // The CM badge shows defensive midfield, but the player can also cover left midfield.
    let wide = save.recruitment_market(tactical("leftMidfield")).unwrap();
    assert_eq!(wide.bargains.iter().map(|p| p.id).collect::<Vec<_>>(), [1]);
    assert!(
        !wide.bargains[0]
            .playing_position
            .roles
            .contains(&"midfielder")
    );
    assert!(save.recruitment_market(tactical("invalid")).is_err());
    let targeted = save
        .recruitment_market(RecruitmentSelection {
            minimum_ca: Some(105),
            maximum_age: Some(21),
            ..selection(false)
        })
        .unwrap();
    assert_eq!(
        targeted.bargains.iter().map(|p| p.id).collect::<Vec<_>>(),
        [1]
    );
    let market = save.recruitment_market(selection(false)).unwrap();
    assert_eq!(market.limits.unwrap().maximum_fee, Some(20_000));
    assert_eq!(
        market.bargains.iter().map(|row| row.id).collect::<Vec<_>>(),
        [1, 6, 5]
    );
    assert_eq!(market.prospects.len(), 1);
    assert_eq!(
        (
            market.prospects[0].id,
            market.prospects[0].age,
            market.prospects[0].pa
        ),
        (1, Some(21), None)
    );
    let shown = save.recruitment_market(selection(true)).unwrap();
    assert_eq!(shown.prospects[0].pa, Some(130));
    let unsupported = save
        .recruitment_market_with_interest(selection(false), true)
        .unwrap();
    assert!(!unsupported.interest_available);
    assert!(!unsupported.interest_incomplete);
    assert_eq!(
        unsupported
            .bargains
            .iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        [1, 6, 5]
    );
    // A player registered elsewhere with our primary contract is not a new signing.
    let linked_path = dir.0.join("linked.sav");
    let mut linked_bytes = fs::read(&source).unwrap();
    let index = Index::open(&source).unwrap();
    let contract = index.block("contract.dat").unwrap().offset as usize + 8 + 80;
    put32(&mut linked_bytes, contract + 4, 0);
    let mut linked_general = general.to_vec();
    linked_general.resize(4007 + 79 * 8, 0);
    put32(&mut linked_general, 4003, 8);
    for i in 0..8 {
        put32(&mut linked_general, 4007 + 79 * i, i as i32);
        put32(&mut linked_general, 4011 + 79 * i, -1);
    }
    let mut linked_blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "general.dat")
        .map(|(name, b)| (name, &linked_bytes[b.offset as usize..][..b.size as usize]))
        .collect();
    linked_blocks.push(("general.dat", &linked_general));
    fs::write(&linked_path, container(&linked_blocks)).unwrap();
    let mut linked = Session::open(&linked_path).unwrap();
    assert_eq!(
        linked.player_directory_club(linked.player(1).unwrap()),
        Some(1)
    );
    assert_eq!(
        linked.contract_club(linked.player(1).unwrap()),
        Some("Club 0")
    );
    let external = linked.recruitment_market(selection(false)).unwrap();
    assert_eq!(
        external.bargains.iter().map(|p| p.id).collect::<Vec<_>>(),
        [6, 5]
    );
    assert!(external.prospects.is_empty());
    let midfielder = |side| RecruitmentSelection {
        role: Some("defensiveMidfielder"),
        side,
        ..selection(false)
    };
    let left = save.recruitment_market(midfielder(Some("left"))).unwrap();
    assert_eq!(
        left.bargains.iter().map(|row| row.id).collect::<Vec<_>>(),
        [1]
    );
    let right = save.recruitment_market(midfielder(Some("right"))).unwrap();
    assert_eq!(
        right.bargains.iter().map(|row| row.id).collect::<Vec<_>>(),
        [3]
    );
    let any_side = save.recruitment_market(midfielder(None)).unwrap();
    assert_eq!(any_side.bargains.len(), 2);
    let side_only = save
        .recruitment_market(RecruitmentSelection {
            role: None,
            ..selection(false)
        })
        .unwrap();
    assert_eq!(side_only.bargains.len(), 3);
    let empty = save.recruitment_depth(None, "433", false).unwrap();
    assert_eq!((empty.squad_size, empty.average_age), (0, None));
    assert!(!save.has_pending_changes());
    save.stage(0, Abilities { ca: 111, pa: 150 }).unwrap();
    let report = save.recruitment_depth(Some(0), "433", false).unwrap();
    let player = report
        .rows
        .iter()
        .flat_map(|row| &row.starters)
        .next()
        .unwrap();
    assert_eq!((player.id, player.ca), (0, Some(111)));
    save.stage(1, Abilities { ca: 125, pa: 130 }).unwrap();
    assert!(
        !development(&save, true)
            .players
            .iter()
            .any(|row| row.id == 1 && row.prospect)
    );
}

#[test]
fn rejects_a_game_save_interrupted_after_writing_the_news_block() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let partial = container(&[
        ("human_manager.dat", &[0; 8]),
        ("scout_manager.dat", &[0; 8]),
        ("news.dat", &[0; 12]),
    ]);
    fs::write(&source, partial).unwrap();
    let error = Session::open(&source).err().unwrap();
    assert!(
        error
            .to_string()
            .contains("terminou antes dos blocos financeiros")
    );
}

#[test]
fn swaps_staff_roles_and_rejects_members_in_multiple_slots() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut clubs = [0; 581 * 2];
    let (club, partner) = clubs.split_at_mut(581);
    put_text(club, 4, b"FC Bayern M\xfcnchen");
    put32(club, 83, 74);
    club[580] = 1;
    put_text(partner, 4, b"FC Bayern M\xfcnchen Amateure");
    put32(partner, 0, 1);
    put32(partner, 83, 74);
    partner[580] = 1;
    for slot in (191..=211).step_by(4).chain((415..=471).step_by(4)) {
        put32(partner, slot, -1);
    }
    put32(partner, 435, 2);
    put32(partner, 439, 6);
    put32(partner, 463, 5);
    let mut general = [0; 3952];
    let today = (2001 << 16) | 194;
    put32(&mut general, 3944, today);
    put_text(&mut general, 2004, b"3.9.68");
    for slot in (191..=211).step_by(4).chain((415..=471).step_by(4)) {
        put32(club, slot, -1);
    }
    for (slot, staff) in [(211, 0), (415, 1), (435, 2), (463, 3), (439, 4), (467, 4)] {
        put32(club, slot, staff);
    }
    let mut staff = [0; 110 * 7];
    let mut names = [0; 60 * 6];
    let mut contracts = [0; 8 + 80 * 6];
    put32(&mut contracts, 4, 6);
    for (id, (job, name)) in [
        (6, "Assistant"),
        (8, "Coach"),
        (9, "Scout"),
        (10, "Physio"),
        (9, "Duplicate"),
    ]
    .into_iter()
    .enumerate()
    {
        let person = &mut staff[110 * id..][..110];
        put32(person, 0, id as i32);
        put32(person, 4, id as i32);
        put32(person, 8, -1);
        put32(person, 12, -1);
        person[61] = job;
        put32(person, 97, -1);
        put_text(&mut names, 60 * id, name.as_bytes());

        let contract = &mut contracts[8 + 80 * id..][..80];
        put32(contract, 0, id as i32);
        put32(contract, 12, 1_500);
        contract[28] = 1;
        put32(contract, 37, (2001 << 16) | 181);
        put32(contract, 45, (2003 << 16) | 181);
        contract[53] = 2;
        put32(contract, 74, -1);
    }
    let player_staff = &mut staff[110 * 5..];
    put32(player_staff, 0, 5);
    put32(player_staff, 8, -1);
    put32(player_staff, 12, -1);
    let partner_scout = &mut staff[110 * 6..];
    put32(partner_scout, 0, 6);
    put32(partner_scout, 4, 5);
    put32(partner_scout, 8, -1);
    put32(partner_scout, 12, -1);
    put32(partner_scout, 57, 1);
    partner_scout[61] = 9;
    put32(partner_scout, 97, -1);
    put_text(&mut names, 60 * 5, b"Partner Scout");
    let (local_contracts, partner_contract) = contracts.split_at_mut(8 + 80 * 5);
    partner_contract.copy_from_slice(&local_contracts[8..88]);
    put32(partner_contract, 0, 6);
    put32(partner_contract, 4, 1);
    let original = container(&[
        ("club.dat", &clubs),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &names),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("contract.dat", &contracts),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let options = save.club_profile(0).unwrap().staff_role_options;
    assert_eq!(
        options.iter().map(|option| option.id).collect::<Vec<_>>(),
        [1, 3]
    );
    assert!(save.stage_club_staff_role_swap(0, 4).is_err());
    assert!(save.stage_club_staff_role_swap(0, 2).is_err());
    let vacancies = save.club_profile(0).unwrap().staff_role_vacancies;
    assert!(vacancies.iter().any(|vacancy| vacancy.id == 9));
    assert!(vacancies.iter().all(|vacancy| vacancy.id != 10));
    assert!(save.stage_club_staff_role_move(0, 1, 10).is_err());
    assert!(save.club_changes().is_empty());
    save.stage_club_staff_role_move(0, 1, 9).unwrap();
    assert_eq!(save.club_changes()[0].label, "Mudança de cargo");
    save.undo_club_field(0, "staff_role_swap", None).unwrap();
    save.stage_club_staff_role_swap(0, 1).unwrap();
    let change = save.club_changes().pop().unwrap();
    assert_eq!(
        change.after,
        "Auxiliar técnico · Coach\nPreparador físico · Assistant"
    );
    save.undo_club_field(0, "staff_role_swap", None).unwrap();
    assert!(save.club_changes().is_empty());
    assert!(save.stage_club_staff_role_exchange(0, 1, 1).is_err());
    assert!(save.stage_club_staff_role_exchange(0, 1, 4).is_err());
    save.stage_club_staff_role_exchange(0, 1, 3).unwrap();
    let change = save.club_changes().pop().unwrap();
    assert_eq!(
        change.after,
        "Preparador físico · Physio\nFisioterapeuta · Coach"
    );
    save.export(&copy).unwrap();
    let index = Index::open(&copy).unwrap();
    let club_offset = index.block("club.dat").unwrap().offset as usize;
    let staff_offset = index.block("staff.dat").unwrap().offset as usize;
    assert_eq!(fs::read(&source).unwrap(), original);
    let mut expected = original.clone();
    put32(&mut expected, club_offset + 415, 3);
    put32(&mut expected, club_offset + 463, 1);
    expected[staff_offset + 110 + 61] = 10;
    expected[staff_offset + 330 + 61] = 8;
    assert_eq!(fs::read(copy).unwrap(), expected);

    let linked_dir = FixtureDir::new();
    let linked_source = linked_dir.0.join("test.sav");
    let mut linked_bytes = original.clone();
    put32(&mut linked_bytes, club_offset + 581 + 463, -1);
    fs::write(&linked_source, &linked_bytes).unwrap();
    let mut save = Session::open(&linked_source).unwrap();
    save.stage_club_staff_role_move(1, 6, 10).unwrap();
    assert!(save.stage_club_staff_role_move(0, 1, 10).is_err());
    save.stage_club_staff_role_move(0, 1, 9).unwrap();
    save.undo_club_field(1, "staff_role_swap", None).unwrap();
    assert_eq!(save.club_changes().len(), 1);
    save.undo_club_field(0, "staff_role_swap", None).unwrap();
    save.stage_club_staff_role_move(0, 1, 10).unwrap();
    assert!(save.stage_club_staff_role_move(1, 6, 10).is_err());

    let standalone_dir = FixtureDir::new();
    let standalone = standalone_dir.0.join("test.sav");
    let moved = standalone_dir.0.join("copy.sav");
    let mut standalone_bytes = original;
    standalone_bytes[club_offset + 580] = 0;
    fs::write(&standalone, &standalone_bytes).unwrap();
    let mut save = Session::open(&standalone).unwrap();
    assert!(save.stage_club_staff_role_move(0, 1, 6).is_err());
    assert!(save.stage_club_staff_role_move(0, 1, 8).is_err());
    save.stage_club_staff_role_move(0, 1, 10).unwrap();
    let change = save.club_changes().pop().unwrap();
    assert_eq!(
        change.after,
        "Preparador físico · Vaga livre\nFisioterapeuta · Coach"
    );
    assert_eq!(
        save.club_profile(0)
            .unwrap()
            .staff
            .iter()
            .find(|row| row.id == 1)
            .unwrap()
            .role,
        "Fisioterapeuta"
    );
    save.undo_club_field(0, "staff_role_swap", None).unwrap();
    assert!(save.club_changes().is_empty());
    save.stage_club_staff_role_move(0, 1, 10).unwrap();
    save.export(&moved).unwrap();
    assert_eq!(fs::read(&standalone).unwrap(), standalone_bytes);
    put32(&mut standalone_bytes, club_offset + 415, -1);
    put32(&mut standalone_bytes, club_offset + 471, 1);
    standalone_bytes[staff_offset + 110 + 61] = 10;
    assert_eq!(fs::read(moved).unwrap(), standalone_bytes);
    let transfer_dir = FixtureDir::new();
    let transfer = transfer_dir.0.join("test.sav");
    let exported = transfer_dir.0.join("copy.sav");
    let mut expected = fs::read(&standalone).unwrap();
    expected[club_offset + 581 + 580] = 0;
    fs::write(&transfer, &expected).unwrap();
    let index = Index::open(&transfer).unwrap();
    let contract_offset = index.block("contract.dat").unwrap().offset as usize + 8 + 3 * 80;
    let mut save = Session::open(&transfer).unwrap();
    let destinations = save
        .find_staff_club_destinations(0, 3, "amateure", 0, 15)
        .unwrap();
    assert_eq!(destinations.total, 1);
    assert_eq!(destinations.items[0].id, 1);
    assert!(
        save.find_staff_club_destinations(0, 3, "amateure", 1, 15)
            .unwrap()
            .items
            .is_empty()
    );
    assert_eq!(
        save.find_staff_club_destinations(0, 3, "leeds", 0, 15)
            .unwrap()
            .total,
        0
    );
    assert_eq!(
        save.find_staff_club_destinations(0, 2, "amateure", 0, 15)
            .unwrap()
            .total,
        0
    );
    assert!(save.stage_staff_club_move(0, 1, 2).is_err());
    save.stage_staff_club_move(0, 1, 3).unwrap();
    assert!(
        !save
            .club_profile(0)
            .unwrap()
            .staff
            .iter()
            .any(|member| member.id == 3)
    );
    let destination = save.club_profile(1).unwrap();
    let preview = destination
        .staff
        .iter()
        .find(|member| member.id == 3)
        .unwrap();
    assert_eq!(preview.role, "Fisioterapeuta");
    assert_eq!(preview.wage, Some(1_500));
    assert!(!preview.can_edit_end);
    assert_eq!(save.club_changes()[0].field, "staff_club_move");
    assert!(save.stage_club_staff_role_move(0, 1, 10).is_err());
    save.undo_club_field(1, "staff_club_move", None).unwrap();
    assert!(save.club_changes().is_empty());
    save.stage_staff_club_move(0, 1, 3).unwrap();
    save.export(&exported).unwrap();
    assert_eq!(fs::read(&transfer).unwrap(), expected);
    put32(&mut expected, club_offset + 463, -1);
    put32(&mut expected, club_offset + 581 + 467, 3);
    put32(&mut expected, staff_offset + 330 + 57, 1);
    put32(&mut expected, staff_offset + 330 + 62, today);
    put32(&mut expected, contract_offset + 4, 1);
    put32(&mut expected, contract_offset + 37, today);
    assert_eq!(fs::read(&exported).unwrap(), expected);
    let mut reopened = Session::open(&exported).unwrap();
    assert!(
        reopened
            .club_profile(1)
            .unwrap()
            .staff
            .iter()
            .any(|member| member.id == 3)
    );
}

#[test]
fn staff_profile_preserves_unedited_bytes_and_undoes_one_attribute() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Test Club");
    for slot in (191..=211).step_by(4).chain((415..=471).step_by(4)) {
        put32(&mut club, slot, -1);
    }
    put32(&mut club, 415, 0);
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut staff = [0; 110 * 18];
    for (id, person) in staff.chunks_exact_mut(110).enumerate() {
        put32(person, 0, id as i32);
        for offset in [8, 12, 57, 97, 101, 105] {
            put32(person, offset, -1);
        }
    }
    put32(&mut staff, 57, 0);
    staff[61] = 15; // A player who also coaches.
    put32(&mut staff, 97, 0);
    put32(&mut staff, 105, 0);
    staff[110 + 61] = 10;
    put32(&mut staff, 110 + 4, 1);
    put32(&mut staff, 110 + 105, 1);
    let mut names = [0; 120];
    put_text(&mut names, 0, b"Dual coach");
    put_text(&mut names, 60, b"Free physio");
    let mut nonplayers = [0; 68 * 2];
    nonplayers[4..6].copy_from_slice(&120i16.to_le_bytes());
    nonplayers[16] = (-35i8) as u8;
    nonplayers[18] = 11;
    put32(&mut nonplayers[68..], 0, 1);
    let original = container(&[
        ("club.dat", &club),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &[0; 70]),
        ("nonplayer.dat", &nonplayers),
        ("first_names.dat", &names),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert_eq!(save.find_staff(StaffSearch::default(), 1, 1).total, 2);
    assert_eq!(
        save.find_staff(
            StaffSearch {
                query: "dual",
                job: Some(8),
                club: Some(0),
                unattached: Some(false),
                ..StaffSearch::default()
            },
            0,
            1
        )
        .items[0]
            .id,
        0
    );
    assert_eq!(
        save.find_staff(
            StaffSearch {
                job: Some(10),
                unattached: Some(true),
                ..StaffSearch::default()
            },
            0,
            1
        )
        .items[0]
            .id,
        1
    );
    for (order, expected) in [
        (StaffOrder::NameDescending, [1, 0]),
        (
            StaffOrder::Role {
                descending: false,
                portuguese: true,
            },
            [1, 0],
        ),
        (
            StaffOrder::Role {
                descending: false,
                portuguese: false,
            },
            [0, 1],
        ),
        (StaffOrder::Club { descending: true }, [0, 1]),
    ] {
        for (start, id) in expected.into_iter().enumerate() {
            assert_eq!(
                save.find_staff(
                    StaffSearch {
                        order,
                        ..StaffSearch::default()
                    },
                    start,
                    1
                )
                .items[0]
                    .id,
                id
            );
        }
    }
    let profile = save.staff_profile(0).unwrap();
    let rating = |key| {
        profile
            .attributes
            .iter()
            .find(|item| item.key == key)
            .unwrap()
    };
    assert_eq!(rating("coaching").value, 9);
    assert_eq!(rating("coaching_style").value, 2);
    assert!(rating("coaching_style").editable);
    assert_eq!(rating("coaching_style").options.len(), 3);
    let preset = cm_save::StaffImprovementPreset::Outfield;
    let preview = save.preview_staff_improvement(0, preset, 20).unwrap();
    assert_eq!(preview.members.len(), 1);
    let member = &preview.members[0];
    assert_eq!(member.id, 0);
    assert!(member.suggested);
    assert_eq!(member.attributes.len(), 1);
    let rating = &member.attributes[0];
    assert_eq!(
        (rating.key, rating.before, rating.after),
        ("coaching", 9, 20)
    );
    assert!(!save.has_pending_changes());
    assert!(save.stage_staff_improvement(preview.id, &[0, 1]).is_err());
    assert!(!save.has_pending_changes());
    save.stage_staff_profile(0, &Default::default(), &[("coaching".into(), 16)].into())
        .unwrap();
    assert!(save.stage_staff_improvement(preview.id, &[0]).is_err());
    assert_eq!(save.staff_attribute_changes()[0].after, 16);
    let preview = save.preview_staff_improvement(0, preset, 15).unwrap();
    assert!(preview.members.is_empty());
    let scouting = save
        .preview_staff_improvement(0, cm_save::StaffImprovementPreset::Scouting, 20)
        .unwrap();
    assert!(!scouting.members[0].suggested);
    assert_eq!(scouting.members[0].attributes.len(), 2);
    save.stage_staff_improvement(scouting.id, &[0]).unwrap();
    let changes = save.staff_attribute_changes();
    assert_eq!(changes.len(), 3);
    assert!(
        changes
            .iter()
            .any(|field| field.key == "coaching" && field.after == 16)
    );
    for field in changes {
        save.undo_staff_attribute(field.id, field.key);
    }
    assert!(!save.has_pending_changes());
    assert!(
        save.stage_staff_profile(
            0,
            &Default::default(),
            &[("coaching".into(), 16), ("physiotherapy".into(), 21),].into()
        )
        .is_err()
    );
    assert!(!save.has_pending_changes());
    save.stage_staff_profile(
        0,
        &Default::default(),
        &[("coaching_style".into(), 2)].into(),
    )
    .unwrap();
    assert!(!save.has_pending_changes());
    save.stage_staff_profile(
        0,
        &Default::default(),
        &[
            ("coaching".into(), 16),
            ("home_reputation".into(), 4_500),
            ("coaching_style".into(), 3),
        ]
        .into(),
    )
    .unwrap();
    assert_eq!(save.staff_attribute_changes().len(), 3);
    save.undo_staff_attribute(0, "home_reputation");
    save.export(&copy).unwrap();
    let reopened = Session::open(&copy).unwrap().staff_profile(0).unwrap();
    assert_eq!(
        reopened
            .attributes
            .iter()
            .find(|field| field.key == "coaching")
            .unwrap()
            .value,
        16
    );
    assert_eq!(fs::read(&source).unwrap(), original);
    let block = Index::open(&source)
        .unwrap()
        .block("nonplayer.dat")
        .unwrap();
    let exported = fs::read(copy).unwrap();
    let changed = original
        .iter()
        .zip(exported.iter())
        .enumerate()
        .filter_map(|(offset, (before, after))| (before != after).then_some(offset as u64))
        .collect::<Vec<_>>();
    assert_eq!(exported.len(), original.len());
    assert_eq!(changed, [block.offset + 16, block.offset + 18]);
    assert_eq!(exported[block.offset as usize + 18], 15);
}

#[test]
fn hires_unattached_staff_at_separate_clubs_without_replacing_contract_records() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Test Club");
    for slot in (191..=211).step_by(4).chain((415..=471).step_by(4)) {
        put32(&mut club, slot, -1);
    }
    let mut other_club = club;
    put32(&mut other_club, 0, 1);
    other_club[4..55].fill(0);
    put_text(&mut other_club, 4, b"Other FC");
    let clubs = [club, other_club].concat();
    let mut general = [0; 4007 + 79 * 3];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    put32(&mut general, 4003, 3);
    put32(&mut general, 4007, -1);
    put32(&mut general, 4011, -1);
    put32(&mut general, 4086, -1);
    put32(&mut general, 4090, -1);
    put32(&mut general, 4165, -1);
    put32(&mut general, 4169, -1);
    let mut staff = [0; 330];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    put32(&mut staff, 36, -1);
    put32(&mut staff, 57, -1);
    staff[61] = 10;
    put32(&mut staff, 97, -1);
    staff.copy_within(..110, 110);
    put32(&mut staff, 110, 1);
    put32(&mut staff, 220, 2);
    let mut name = [0; 60];
    put_text(&mut name, 0, b"Example Physio");
    let mut contracts = [0; 8 + 80 + 13];
    put32(&mut contracts, 4, 1);
    put32(&mut contracts, 8, -1);
    contracts[100] = 7;
    let transfer = [0; 16 + 300 + 10 + 72 + 18 + 12 + 24 + 2 + 12 + 32 + 8];
    let bytes = container(&[
        ("club.dat", &clubs),
        ("staff.dat", &staff),
        ("general.dat", &general),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("nat_club.dat", &[]),
        ("transfer.dat", &transfer),
        ("contract.dat", &contracts),
    ]);
    fs::write(&source, &bytes).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert_eq!(
        save.find_staff_hires(0, "physio", 0, 15).unwrap().items[0].id,
        0
    );
    assert!(save.stage_staff_hire(0, 0, 500, "2000-01-01").is_err());
    save.stage_staff_hire(0, 0, 500, "2002-06-30").unwrap();
    let profile = save.club_profile(0).unwrap();
    assert_eq!(profile.staff[0].name, "Example Physio");
    assert_eq!(profile.staff[0].wage, Some(500));
    assert!(!profile.staff[0].can_edit_end);
    assert!(save.stage_staff_hire(0, 1, 600, "2003-06-30").is_err());
    assert!(save.stage_staff_hire(1, 0, 600, "2003-06-30").is_err());
    let candidates = save.find_staff_hires(1, "physio", 0, 15).unwrap();
    assert_eq!(candidates.total, 1);
    assert_eq!(candidates.items[0].id, 1);
    save.stage_staff_hire(1, 1, 600, "2003-06-30").unwrap();
    save.undo_club_field(0, "staff_hire", None).unwrap();
    assert!(save.club_profile(0).unwrap().staff.is_empty());
    assert_eq!(save.club_profile(1).unwrap().staff[0].id, 1);
    save.stage_staff_hire(0, 0, 500, "2002-06-30").unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let index = Index::open(&copy).unwrap();
    let data = fs::read(&copy).unwrap();
    let block = index.block("contract.dat").unwrap();
    let position = block.offset as usize;
    assert_eq!(block.size as usize, contracts.len() + 160);
    assert_eq!(&data[position + 4..position + 8], &3i32.to_le_bytes());
    assert_eq!(&data[position + 8..position + 88], &contracts[8..88]);
    assert_eq!(&data[position + 248..position + 261], &contracts[88..]);
    let mut reopened = Session::open(&copy).unwrap();
    let profile = reopened.club_profile(0).unwrap();
    assert_eq!(profile.staff[0].role, "Fisioterapeuta");
    assert_eq!(profile.staff[0].wage, Some(500));
    assert_eq!(profile.staff[0].ends_on.as_deref(), Some("2002-06-30"));
    let other_profile = reopened.club_profile(1).unwrap();
    assert_eq!(other_profile.staff[0].id, 1);
    assert_eq!(other_profile.staff[0].wage, Some(600));
    assert_eq!(
        other_profile.staff[0].ends_on.as_deref(),
        Some("2003-06-30")
    );

    reopened
        .stage_club(
            0,
            &[
                ("staff_end_0".into(), "2002-07-01".into()),
                ("staff_wage_0".into(), "550".into()),
            ]
            .into(),
        )
        .unwrap();
    let preview = reopened.preview_staff_renewal(0, 3).unwrap();
    assert_eq!(preview.members.len(), 1);
    let member = &preview.members[0];
    assert_eq!(member.id, 0);
    assert_eq!(member.terms.before, "2002-07-01");
    assert_eq!(member.terms.after, "2005-07-01");
    assert_eq!(member.terms.wage, 550);
    assert!(member.terms.suggested);
    assert!(reopened.stage_staff_renewal(preview.id, &[0, 1]).is_err());
    reopened.stage_staff_renewal(preview.id, &[0]).unwrap();
    assert!(reopened.club_changes().iter().any(|change| {
        change.field == "staff_end_0" && change.staff_renewal_batch == Some(preview.id)
    }));
    let renewed = reopened.club_profile(0).unwrap();
    assert_eq!(renewed.staff[0].ends_on.as_deref(), Some("2005-07-01"));
    assert_eq!(renewed.staff[0].wage, Some(550));
    let untouched = reopened.club_profile(1).unwrap();
    assert_eq!(untouched.staff[0].ends_on, other_profile.staff[0].ends_on);
    assert_eq!(untouched.staff[0].wage, other_profile.staff[0].wage);
    reopened
        .undo_club_field(0, &format!("staff_renewal_batch_{}", preview.id), None)
        .unwrap();
    let restored = reopened.club_profile(0).unwrap();
    assert_eq!(restored.staff[0].ends_on.as_deref(), Some("2002-07-01"));
    assert_eq!(restored.staff[0].wage, Some(550));
    reopened.undo_club_field(0, "staff_end_0", None).unwrap();
    reopened.undo_club_field(0, "staff_wage_0", None).unwrap();

    reopened.stage_staff_release(0).unwrap();
    assert!(reopened.club_profile(0).unwrap().staff.is_empty());
    assert!(
        reopened
            .staff_profile(0)
            .unwrap()
            .pending_placement
            .unwrap()
            .unattached
    );
    assert!(reopened.stage_staff_release(0).is_err());
    reopened.undo_club_field(0, "staff_release", None).unwrap();
    assert_eq!(reopened.staff_profile(0).unwrap().contract.wage, Some(500));
    reopened.stage_staff_release(0).unwrap();
    let released = dir.0.join("occupied.sav");
    reopened.export(&released).unwrap();
    let mut released = Session::open(&released).unwrap();
    assert!(released.staff_profile(0).unwrap().person.unattached);
    assert_eq!(released.staff_profile(1).unwrap().contract.wage, Some(600));

    let linked_source = dir.0.join("linked.sav");
    let mut linked_bytes = bytes;
    let index = Index::open(&source).unwrap();
    let clubs = index.block("club.dat").unwrap().offset as usize;
    // Existing vacancies can be occupied by unresolved staff references.
    for (club, incumbent) in [(0, 100), (1, 101)] {
        linked_bytes[clubs + club * 581 + 580] = 1;
        put32(&mut linked_bytes, clubs + club * 581 + 463, incumbent);
    }
    fs::write(&linked_source, linked_bytes).unwrap();
    fs::write(
        dir.0.join("clubs_9cf.cfg"),
        "0x14;Test Club\n0x18;Other FC\n",
    )
    .unwrap();
    fs::write(dir.0.join("main_b_team_links.cfg"), "0x14;0x18\n").unwrap();
    let mut linked = Session::open(&linked_source).unwrap();
    assert_eq!(linked.load_club_links(&dir.0).unwrap(), 1);
    linked.stage_staff_hire(0, 0, 500, "2002-06-30").unwrap();
    assert_eq!(
        linked.find_staff_hires(1, "physio", 0, 15).unwrap().total,
        0
    );
    assert!(linked.stage_staff_hire(1, 1, 600, "2003-06-30").is_err());
    linked.undo_club_field(0, "staff_hire", None).unwrap();
    linked.stage_staff_hire(1, 1, 600, "2003-06-30").unwrap();
}

#[test]
fn swaps_chairman_with_a_director_and_preserves_the_director_job_code() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    for slot in (191..=211).step_by(4).chain((415..=471).step_by(4)) {
        put32(&mut club, slot, -1);
    }
    for (slot, id) in [(191, 0), (195, 1), (199, 2), (203, 2)] {
        put32(&mut club, slot, id);
    }
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut names = [0; 60 * 3];
    let mut staff = [0; 110 * 4];
    for (id, (name, job)) in [("Chair", 1), ("Director", 4), ("Duplicate", 2)]
        .into_iter()
        .enumerate()
    {
        put_text(&mut names, id * 60, name.as_bytes());
        let row = &mut staff[id * 110..][..110];
        put32(row, 0, id as i32);
        put32(row, 4, id as i32);
        put32(row, 8, -1);
        put32(row, 12, -1);
        row[61] = job;
        put32(row, 97, -1);
    }
    let player = &mut staff[110 * 3..];
    put32(player, 0, 3);
    put32(player, 8, -1);
    put32(player, 12, -1);
    let original = container(&[
        ("club.dat", &club),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &names),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("contract.dat", &[0; 8]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let options = save.club_profile(0).unwrap().chairman_swap_options;
    assert_eq!(
        options.iter().map(|option| option.id).collect::<Vec<_>>(),
        [1]
    );
    assert!(save.stage_club_chairman_swap(0, 2).is_err());
    save.stage_club_chairman_swap(0, 1).unwrap();
    assert!(save.stage_club_chairman_swap(0, 1).is_err());
    let change = save.club_changes().pop().unwrap();
    assert_eq!(change.after, "Presidente · Director\nDiretor · Chair");
    assert!(
        save.club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "chairman" && field.display == "Director" })
    );
    save.undo_club_field(0, "chairman_swap", None).unwrap();
    assert!(save.club_changes().is_empty());
    save.stage_club_chairman_swap(0, 1).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(source).unwrap(), original);
    let index = Index::open(&copy).unwrap();
    let club = index.block("club.dat").unwrap().offset as usize;
    let staff = index.block("staff.dat").unwrap().offset as usize;
    let mut expected = original;
    put32(&mut expected, club + 191, 1);
    put32(&mut expected, club + 195, 0);
    expected[staff + 61] = 4;
    expected[staff + 110 + 61] = 1;
    assert_eq!(fs::read(copy).unwrap(), expected);
}

#[test]
fn distinguishes_homonymous_clubs_across_directory_pages() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut clubs = [0; 5 * 581];
    for (id, (club, (country, stadium, division))) in clubs
        .as_chunks_mut::<581>()
        .0
        .iter_mut()
        .zip([(0, 0, 0), (0, 0, 0), (0, 0, 1), (0, 1, 0), (-1, -1, -1)])
        .enumerate()
    {
        put32(club, 0, id as i32);
        put_text(club, 4, b"Uniao");
        put32(club, 83, country);
        put32(club, 87, division);
        put32(club, 105, stadium);
    }
    let mut countries = [0; 2 * 290];
    put_text(&mut countries, 4, b"Brasil");
    put32(&mut countries, 290, 1);
    put_text(&mut countries, 290 + 4, b"Argentina");
    let mut stadiums = [0; 2 * 78];
    put_text(&mut stadiums, 4, b"Campo A");
    put32(&mut stadiums, 78, 1);
    put_text(&mut stadiums, 78 + 4, b"Campo B");
    put32(&mut stadiums, 78 + 56, 1);
    let mut cities = [0; 2 * 56];
    put_text(&mut cities, 4, b"Santos");
    put32(&mut cities, 56, 1);
    put_text(&mut cities, 56 + 4, b"Buenos Aires");
    put32(&mut cities, 56 + 31, 1);
    let mut divisions = [0; 2 * 107];
    put_text(&mut divisions, 4, b"Liga A");
    put32(&mut divisions, 107, 1);
    put_text(&mut divisions, 107 + 4, b"Liga B");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let mut first_name = [0; 60];
    put_text(&mut first_name, 0, b"Jogador");
    fs::write(
        &source,
        container(&[
            ("club.dat", &clubs),
            ("nation.dat", &countries),
            ("stadium.dat", &stadiums),
            ("city.dat", &cities),
            ("club_comp.dat", &divisions),
            ("staff.dat", &staff),
            ("player.dat", &[0; 70]),
            ("first_names.dat", &first_name),
            ("second_names.dat", &[]),
            ("common_names.dat", &[]),
        ]),
    )
    .unwrap();
    let save = Session::open(&source).unwrap();
    for (index, (city, country, division, show_id)) in [
        (Some("Santos"), Some("Brasil"), Some("Liga A"), true),
        (Some("Santos"), Some("Brasil"), Some("Liga A"), true),
        (Some("Santos"), Some("Brasil"), Some("Liga B"), false),
        (Some("Buenos Aires"), Some("Argentina"), None, false),
        (None, None, None, false),
    ]
    .into_iter()
    .enumerate()
    {
        let page = save.club_directory("uniao", index, 1);
        assert_eq!(page.total, 5);
        let [entry] = page.items.as_slice() else {
            panic!("Expected one club on page {index}");
        };
        assert_eq!(entry.club.id, index as i32);
        assert_eq!(
            (entry.city, entry.country, entry.division, entry.show_id),
            (city, country, division, show_id)
        );
    }
    let countries = save.club_directory_countries();
    assert_eq!(countries.len(), 2);
    let argentina = countries
        .iter()
        .find(|country| country.label == "Argentina")
        .unwrap();
    let page = save.club_directory_in_country("uniao", Some(argentina.id), 0, 1);
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].club.id, 3);
    assert_eq!(
        save.club_directory_in_country("uniao", Some(argentina.id), 1, 1)
            .total,
        1
    );
}

#[test]
fn protects_executable_club_names_and_resolves_official_linked_teams() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut clubs = [0; 4 * 581];
    put_text(&mut clubs, 4, b"Arsenal");
    put_text(&mut clubs, 56, b"Arsenal");
    put32(&mut clubs, 581, 1);
    put_text(&mut clubs, 581 + 4, b"Fulham");
    for (id, name) in [
        (2, b"FC Bayern M\xfcnchen".as_slice()),
        (3, b"FC Bayern M\xfcnchen Amateure".as_slice()),
    ] {
        let club = &mut clubs[id * 581..][..581];
        put32(club, 0, id as i32);
        put_text(club, 4, name);
        put32(club, 83, 74);
        club[580] = 1;
    }
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let mut first_name = [0; 60];
    put_text(&mut first_name, 0, b"Jogador");
    let original = container(&[
        ("club.dat", &clubs),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &first_name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let rename = |field: &str, name: &str| BTreeMap::from([(field.into(), name.into())]);
    let profile = save.club_profile(0).unwrap();
    assert!(
        profile
            .fields
            .iter()
            .any(|field| { field.key == "name" && !field.editable && field.detail.is_some() })
    );
    assert!(
        save.stage_club(0, &rename("name", "Arsenal União"))
            .is_err()
    );
    assert!(save.stage_club(1, &rename("name", "  arsenal ")).is_err());
    assert!(
        save.stage_club(1, &rename("name", "VÉLEZ SARSFIELD"))
            .is_err()
    );
    assert!(save.club_changes().is_empty());
    for (id, partner, relation) in [(2, 3, "Equipe vinculada"), (3, 2, "Clube principal")] {
        let profile = save.club_profile(id).unwrap();
        assert!(!profile.linked_team_unresolved);
        let link = profile.linked_team.unwrap();
        assert_eq!(link.id, partner);
        assert_eq!(link.detail.as_deref(), Some(relation));
    }
    assert!(
        save.stage_club(1, &rename("name", "1.FC Köln U23"))
            .is_err()
    );
    save.stage_club(0, &rename("short_name", "Arsenal União"))
        .unwrap();
    save.stage_club(1, &rename("name", "Fulham União")).unwrap();
    save.export(&copy).unwrap();
    let index = Index::open(&copy).unwrap();
    let offset = index.block("club.dat").unwrap().offset as usize;
    let mut expected = original.clone();
    put_text(&mut expected, offset + 56, b"Arsenal Uni\xe3o");
    put_text(&mut expected, offset + 581 + 4, b"Fulham Uni\xe3o");
    assert_eq!(fs::read(&source).unwrap(), original);
    assert_eq!(fs::read(copy).unwrap(), expected);

    let localized_path = dir.0.join("localized.sav");
    for (id, name) in [
        (2, b"FC Bayern Munique".as_slice()),
        (3, b"FC Bayern Munique (A)".as_slice()),
    ] {
        let start = offset + id * 581 + 4;
        expected[start..][..52].fill(0);
        put_text(&mut expected, start, name);
    }
    fs::write(&localized_path, expected).unwrap();
    let mut localized = Session::open(&localized_path).unwrap();
    for (id, partner) in [(2, 3), (3, 2)] {
        assert_eq!(
            localized.club_profile(id).unwrap().linked_team.unwrap().id,
            partner
        );
    }
    assert!(localized.stage_club(2, &rename("name", "Bayern")).is_err());
}

#[test]
fn reorders_edited_competition_years_and_preserves_record_identity() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let data = fixture();
    let index = Index::read(Cursor::new(&data), data.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| !matches!(*name, "club.dat" | "general.dat"))
        .map(|(name, block)| (name, &data[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut clubs = [0; 3 * 581];
    for (id, name) in [b"Clube A", b"Clube B", b"Clube C"].into_iter().enumerate() {
        let row = &mut clubs[id * 581..][..581];
        put32(row, 0, id as i32);
        put_text(row, 4, name);
    }
    let mut competitions = [0; 2 * 107];
    let mut general = [0; 4000];
    put32(&mut general, 3944, 2003 << 16);
    put_text(&mut competitions, 4, b"Liga");
    put32(&mut competitions, 107, 1);
    put_text(&mut competitions, 111, b"Copa");
    let mut history = [255; 3 * 26];
    for (i, (id, competition, year, places, host)) in [
        (35, 0, 2002_i16, [0, 1, 2], 1),
        (47, 0, 2000_i16, [1, 0, -1], 2),
        (72, 1, 2004_i16, [1, 0, -1], 1),
    ]
    .into_iter()
    .enumerate()
    {
        let row = &mut history[i * 26..][..26];
        put32(row, 0, id);
        put32(row, 4, competition);
        put_text(row, 8, &year.to_le_bytes());
        for (place, club) in places.into_iter().enumerate() {
            put32(row, 10 + 4 * place, club);
        }
        put32(row, 22, host);
    }
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general),
        ("club_comp.dat", &competitions),
        ("club_comp_history.dat", &history),
    ]);
    let original = container(&blocks);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert_eq!(save.club_podium(0, 1).unwrap().year_max, 2003);
    assert_eq!(
        save.stage_club_podium(0, 1, 2004, [1, 0, -1])
            .unwrap_err()
            .field(),
        Some("honour-year")
    );
    let legacy = save.club_podium(0, 2).unwrap();
    assert_eq!((legacy.year, legacy.year_max), (2004, 2003));
    save.stage_club_podium(0, 2, 2004, [0, 1, -1]).unwrap();
    save.undo_club_podium(2).unwrap();
    save.stage_club_podium(0, 2, 2003, [1, 0, -1]).unwrap();
    save.undo_club_podium(2).unwrap();
    assert!(save.stage_club_podium(2, 1, 2000, [0, 1, 2]).is_err());
    assert!(save.stage_club_podium(0, 1, 2000, [1, 1, -1]).is_err());
    assert!(save.stage_club_podium(0, 1, 2002, [0, -1, 2]).is_err());
    assert!(save.stage_club_podium(0, 1, 2003, [-1; 3]).is_err());
    assert!(save.club_changes().is_empty());
    save.stage_club_podium(0, 1, 2003, [2, -1, 0]).unwrap();
    let changes = save.club_changes();
    assert_eq!(changes[0].honour_clubs, ["Clube B", "Clube A", "Clube C"]);
    assert_eq!(save.club_podium(2, 1).unwrap().clubs[0].label, "Clube C");
    assert_eq!(
        save.club_honours(1, 0, 10)
            .unwrap()
            .items
            .iter()
            .find(|row| row.id == 1)
            .unwrap()
            .place,
        None
    );
    save.stage_club_podium(0, 0, 2000, [0, 1, 2]).unwrap();
    assert!(save.undo_club_podium(1).is_err());
    save.undo_club_podium(0).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), original);

    let mut expected = original;
    let saved = Index::open(&copy).unwrap();
    let offset = saved.block("club_comp_history.dat").unwrap().offset as usize;
    expected[offset..][..52].copy_from_slice(&[&history[26..52], &history[..26]].concat());
    put_text(&mut expected, offset + 8, &2003_i16.to_le_bytes());
    put32(&mut expected, offset + 10, 2);
    put32(&mut expected, offset + 14, -1);
    put32(&mut expected, offset + 18, 0);
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let reopened = Session::open(&copy).unwrap();
    assert!(reopened.club_changes().is_empty());
    let rows = reopened.club_honours(2, 0, 1).unwrap();
    assert_eq!(rows.total, 2);
    assert_eq!((rows.items[0].year, rows.items[0].place), (2003, Some(1)));
}

#[test]
fn expands_competition_history_and_synchronizes_both_indexes() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let data = fixture();
    let index = Index::read(Cursor::new(&data), data.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| !matches!(*name, "club.dat" | "index.dat" | "general.dat"))
        .map(|(name, block)| (name, &data[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut database = [0; 879];
    put_text(&mut database, 812, b"club_comp_history.dat");
    put32(&mut database, 867, 1);
    let mut general = [0; 4000];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, 2003 << 16);
    let mut competition = [0; 107];
    put_text(&mut competition, 4, b"Liga");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    let mut history = [255; 26];
    put32(&mut history, 0, 50);
    put32(&mut history, 4, 0);
    put_text(&mut history, 8, &2000_i16.to_le_bytes());
    put32(&mut history, 10, 0);
    blocks.extend([
        ("club.dat", &club[..]),
        ("index.dat", &database[..]),
        ("general.dat", &general),
        ("club_comp.dat", &competition),
        ("club_comp_history.dat", &history),
    ]);
    let original = container(&blocks);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert_eq!(save.club_honour_competitions(0, "liga", 0, 10).total, 1);
    assert!(save.stage_new_club_podium(0, 0, 2003, [0, -1, -1]).is_err());
    assert!(save.stage_new_club_podium(0, 0, 2000, [0, -1, -1]).is_err());
    save.stage_new_club_podium(0, 0, 2001, [0, -1, -1]).unwrap();
    let change = save.club_changes().pop().unwrap();
    assert_eq!(change.before, "Sem registro");
    assert!(save.club_honours(0, 0, 10).unwrap().items[0].pending);
    let key = change.honour_id.unwrap();
    assert_eq!(save.club_podium(0, key).unwrap().year_max, 2002);
    save.stage_club_podium(0, key, 2002, [0, -1, -1]).unwrap();
    assert_eq!(save.club_podium(0, key).unwrap().year, 2002);
    save.undo_club_podium(key).unwrap();
    assert!(save.club_changes().is_empty());
    save.stage_new_club_podium(0, 0, 2001, [0, -1, -1]).unwrap();
    save.stage_club_podium(0, 0, 1999, [0, -1, -1]).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), original);

    let bytes = fs::read(&copy).unwrap();
    let index = Index::open(&copy).unwrap();
    let expansion = index.block("club_comp_history.dat").unwrap();
    assert_eq!(
        (expansion.offset as usize, expansion.size),
        (original.len(), 52)
    );
    let rows = &bytes[expansion.offset as usize..];
    assert_eq!(&rows[..4], &51_i32.to_le_bytes());
    assert_eq!(&rows[8..10], &2001_i16.to_le_bytes());
    assert_eq!(&rows[26..30], &50_i32.to_le_bytes());
    assert_eq!(&rows[34..36], &1999_i16.to_le_bytes());
    let database = index.block("index.dat").unwrap().offset as usize;
    assert_eq!(&bytes[database + 867..][..4], &2_i32.to_le_bytes());
    let reopened = Session::open(&copy).unwrap();
    assert_eq!(reopened.club_honours(0, 0, 10).unwrap().items.len(), 2);

    save.stage_new_club_podium(0, 0, 2001, [0, -1, -1]).unwrap();
    save.stage_club_podium(0, 0, 1999, [0, -1, -1]).unwrap();
    save.stage_club_podium_removal(0, 0).unwrap();
    let removal = save
        .club_changes()
        .into_iter()
        .find(|change| change.field == "podium_removal")
        .unwrap();
    assert_eq!(removal.after, "Sem registro");
    assert_eq!(removal.honour_clubs, ["Clube A"]);
    assert!(save.club_honours(0, 0, 10).unwrap().items[1].removal_pending);
    assert!(save.stage_club_podium(0, 0, 1998, [0, -1, -1]).is_err());
    assert!(save.stage_new_club_podium(0, 0, 1999, [0, -1, -1]).is_err());
    save.undo_club_podium(0).unwrap();
    assert_eq!(save.club_podium(0, 0).unwrap().year, 1999);
    save.stage_club_podium_removal(0, 0).unwrap();
    let removed = FixtureDir::new();
    let resized = removed.0.join("copy.sav");
    save.export(&resized).unwrap();
    let reopened = Session::open(&resized).unwrap();
    let page = reopened.club_honours(0, 0, 10).unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].year, 2001);

    let mut save = Session::open(&source).unwrap();
    save.stage_club_podium_removal(0, 0).unwrap();
    let empty = FixtureDir::new();
    let empty_copy = empty.0.join("copy.sav");
    save.export(&empty_copy).unwrap();
    assert_eq!(
        Index::open(&empty_copy)
            .unwrap()
            .block("club_comp_history.dat")
            .unwrap()
            .size,
        0
    );
    assert_eq!(
        Session::open(&empty_copy)
            .unwrap()
            .club_honours(0, 0, 10)
            .unwrap()
            .total,
        0
    );
}

#[test]
fn exports_club_and_player_together_without_changing_other_records() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut clubs = [0; 2 * 581];
    put_text(&mut clubs, 4, b"Clube A");
    put_text(&mut clubs, 56, b"A");
    clubs[55] = 3;
    clubs[95] = 6;
    put32(&mut clubs, 96, 2);
    clubs[100] = 1;
    clubs[114] = 3;
    clubs[155..179].fill(255);
    put32(&mut clubs, 167, 0);
    clubs[179..191].fill(255);
    put32(&mut clubs, 581, 1);
    put_text(&mut clubs, 585, b"Clube B");
    put32(&mut clubs, 581 + 87, 1);
    put32(&mut clubs, 581 + 91, -1);
    put32(&mut clubs, 581 + 96, -1);
    clubs[581 + 95] = 12;
    put32(&mut clubs, 581 + 105, 1);
    clubs[581 + 130] = 255;
    clubs[581 + 179..581 + 191].fill(255);
    clubs[580] = 1;
    clubs[581 + 580] = 1;
    let mut stadiums = [0; 2 * 78];
    put_text(&mut stadiums, 4, b"Campo A");
    put32(&mut stadiums, 60, 900);
    put32(&mut stadiums, 78, 1);
    put_text(&mut stadiums, 82, b"Campo B");
    put32(&mut stadiums, 78 + 60, 1000);
    put32(&mut stadiums, 78 + 64, 800);
    put32(&mut stadiums, 78 + 68, -1);
    put32(&mut stadiums, 78 + 72, 0);
    stadiums[76] = 1;
    let mut cities = [0; 2 * 56];
    put_text(&mut cities, 4, b"S\xe3o Jo\xe3o");
    put32(&mut cities, 31, -1);
    put32(&mut cities, 56, 1);
    put_text(&mut cities, 60, b"Ribeir\xe3o Novo");
    let mut nation = [0; 290];
    put_text(&mut nation, 4, b"Brasil");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    staff[94] = 5;
    let mut player = [0; 70];
    player[5] = 110;
    let mut name = [0; 60];
    put_text(&mut name, 0, b"Jogador");
    let mut finances = [0; 2 * 359];
    for (offset, amount) in [(112, 13_i64), (120, 84), (272, 505), (280, 807)] {
        put_text(&mut finances, offset, &amount.to_le_bytes());
    }
    put_text(&mut finances, 40, &17_i64.to_le_bytes());
    put32(&mut finances, 16, 40);
    put32(&mut finances, 20, 60);
    put32(&mut finances, 24, 100);
    put32(&mut finances, 160, 171);
    put32(&mut finances, 328, 84);
    put32(&mut finances, 228, 23);
    let mut competition = [0; 3 * 107];
    put_text(&mut competition, 4, b"Liga");
    put32(&mut competition, 107, 1);
    put_text(&mut competition, 107 + 4, b"Liga 2");
    put32(&mut competition, 214, 2);
    put_text(&mut competition, 214 + 4, b"Copa");
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut colour = [0; 58];
    put_text(&mut colour, 4, b"Blue 3");
    colour[55..].copy_from_slice(&[0x00, 0x09, 0xC8]);
    let original = container(&[
        ("club.dat", &clubs),
        ("club_comp.dat", &competition),
        ("colour.dat", &colour),
        ("general.dat", &general),
        ("nat_club.dat", &[]),
        ("finance.dat", &finances),
        ("stadium.dat", &stadiums),
        ("city.dat", &cities),
        ("nation.dat", &nation),
        ("staff.dat", &staff),
        ("player.dat", &player),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
        ("Opaque.dat", b"preserve all bytes"),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert_eq!(save.players_in_squad("", Some(0), Some(1), 0, 10).total, 1);
    assert_eq!(save.players_in_squad("", Some(0), Some(2), 0, 10).total, 0);
    let palette = save.club_profile(0).unwrap().colours;
    assert_eq!(palette.len(), 1);
    assert_eq!(palette[0].id, 0);
    assert_eq!(palette[0].label, "Blue 3");
    assert_eq!(palette[0].detail.as_deref(), Some("#0009C8"));
    assert!(save.club_profile(0).unwrap().alternate_ground.is_none());
    let stage = |save: &mut Session, input: &[(&str, &str)]| {
        save.stage_club(
            0,
            &input
                .iter()
                .map(|&(k, v)| (k.to_owned(), v.to_owned()))
                .collect::<BTreeMap<_, _>>(),
        )
    };
    assert!(stage(&mut save, &[("name", "Nome provisório"), ("rival_1", "0")]).is_err());
    assert!(save.club_changes().is_empty());
    assert!(!save.has_pending_changes());
    assert!(
        save.club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| field.key == "ground_covered"
                && !field.editable
                && field.display == "Indefinido")
    );
    assert!(stage(&mut save, &[("ground_covered", "1")]).is_err());
    assert!(save.club_profile(0).unwrap().linked_team_unresolved);
    let nested = FixtureDir(dir.0.join("careers"));
    fs::create_dir(&nested.0).unwrap();
    let nested_source = nested.0.join("linked.sav");
    fs::write(&nested_source, &original).unwrap();
    let mut detected = Session::open(&nested_source).unwrap();
    assert_eq!(detected.detect_club_links(&nested_source), None);
    assert!(detected.club_profile(0).unwrap().linked_team_unresolved);
    fs::write(nested.0.join("clubs_9cf.cfg"), "invalid catalogue").unwrap();
    fs::write(nested.0.join("main_b_team_links.cfg"), "0x14;0x18").unwrap();
    fs::write(dir.0.join("clubs_9cf.cfg"), "0x14;Clube A\n0X18;Clube B\n").unwrap();
    let links = dir.0.join("main_b_team_links.cfg");
    fs::write(&links, "0x14;0x18 // par").unwrap();
    assert_eq!(detected.detect_club_links(&nested_source), Some(1));
    assert_eq!(detected.club_profile(0).unwrap().linked_team.unwrap().id, 1);
    assert!(!detected.has_pending_changes());
    assert_eq!(save.load_club_links(&dir.0).unwrap(), 1);
    assert_eq!(save.club_profile(0).unwrap().linked_team.unwrap().id, 1);
    assert_eq!(save.club_profile(1).unwrap().linked_team.unwrap().id, 0);
    let padded_source = dir.0.join("padded-club-name.sav");
    let club_block = Index::read(Cursor::new(&original), original.len() as u64)
        .unwrap()
        .block("club.dat")
        .unwrap();
    let mut padded = original.clone();
    put_text(&mut padded, club_block.offset as usize + 585, b"Clube B ");
    fs::write(&padded_source, &padded).unwrap();
    let mut padded_save = Session::open(&padded_source).unwrap();
    assert_eq!(padded_save.load_club_links(&dir.0).unwrap(), 1);
    assert_eq!(
        padded_save.club_profile(0).unwrap().linked_team.unwrap().id,
        1
    );
    assert_eq!(fs::read(padded_source).unwrap(), padded);
    fs::write(&links, "0x14;0x18\n0x18;0x14").unwrap();
    assert!(save.load_club_links(&dir.0).is_err());
    assert_eq!(save.club_profile(0).unwrap().linked_team.unwrap().id, 1);
    assert!(save.club_changes().is_empty());
    fs::remove_file(dir.0.join("clubs_9cf.cfg")).unwrap();
    fs::remove_file(links).unwrap();
    stage(
        &mut save,
        &[
            ("name", "União Atlético"),
            ("short_name", "União"),
            ("rival_1", "1"),
            ("stadium", "1"),
            ("balance", "-5000"),
        ],
    )
    .unwrap();
    assert!(stage(&mut save, &[("rival_2", "1")]).is_err());
    assert!(save.has_pending_changes());
    assert!(save.changed_players().next().is_none());
    let alternate = save.club_profile(0).unwrap().alternate_ground.unwrap();
    assert_eq!(alternate.label, "Campo A");
    assert_eq!(
        stage(
            &mut save,
            &[("capacity", "1300"), ("alternate_seats", "901")],
        )
        .unwrap_err()
        .field(),
        Some("alternate_seats")
    );
    assert!(
        save.club_changes()
            .iter()
            .all(|change| change.ground_id.is_none())
    );
    assert_eq!(
        stage(
            &mut save,
            &[("reserve_stadium", "1"), ("alternate_capacity", "950")],
        )
        .unwrap_err()
        .field(),
        Some("reserve_stadium")
    );
    let rival_detail = |save: &mut Session| {
        save.club_profile(0)
            .unwrap()
            .fields
            .into_iter()
            .find(|field| field.key == "rival_1")
            .unwrap()
            .detail
            .unwrap()
    };
    assert_eq!(
        rival_detail(&mut save),
        "Apenas este clube registra a rivalidade."
    );
    assert!(
        save.stage_club_rival_reciprocal(0, "rival_2", 1, true)
            .is_err()
    );
    save.stage_club_rival_reciprocal(0, "rival_1", 1, true)
        .unwrap();
    assert_eq!(
        rival_detail(&mut save),
        "Os dois clubes registram a rivalidade."
    );
    assert!(save.club_changes().iter().any(|change| {
        change.id == 1 && change.field == "rival_1" && change.after == "Clube A"
    }));
    save.undo_club_field(1, "rival_1", None).unwrap();
    assert_eq!(
        rival_detail(&mut save),
        "Apenas este clube registra a rivalidade."
    );
    save.stage_club(1, &BTreeMap::from([("rival_3".to_owned(), "0".to_owned())]))
        .unwrap();
    save.stage_club_rival_reciprocal(0, "rival_1", 1, false)
        .unwrap();
    assert_eq!(
        rival_detail(&mut save),
        "Apenas este clube registra a rivalidade."
    );
    save.undo_club_field(0, "short_name", None).unwrap();
    assert!(stage(&mut save, &[("capacity", "600")]).is_err());
    assert!(stage(&mut save, &[("expansion", "-2")]).is_err());
    assert!(stage(&mut save, &[("stadium", "0"), ("expansion", "900")]).is_err());
    stage(&mut save, &[("capacity", "1200"), ("seats", "1100")]).unwrap();
    assert!(save.undo_club_field(0, "capacity", Some(1)).is_err());
    save.undo_club_field(0, "seats", Some(1)).unwrap();
    stage(&mut save, &[("expansion", "900")]).unwrap();
    save.undo_club_field(0, "expansion", Some(1)).unwrap();
    assert!(
        save.club_profile(1)
            .unwrap()
            .fields
            .iter()
            .any(|field| field.key == "expansion" && field.value == "-1")
    );
    stage(&mut save, &[("expansion", "1500")]).unwrap();
    let changes = save.club_changes();
    assert_eq!(changes.len(), 6);
    assert_eq!(changes.last().unwrap().field, "expansion");
    assert_eq!(changes.last().unwrap().ground_clubs, ["Clube A", "Clube B"]);
    assert!(
        save.club_profile(1)
            .unwrap()
            .fields
            .iter()
            .any(|field| field.key == "capacity" && field.value == "1200")
    );
    assert!(
        stage(
            &mut save,
            &[
                ("transfer_income", "4200000000"),
                ("transfer_income_month", "-1")
            ],
        )
        .is_err()
    );
    assert_eq!(save.club_changes().len(), 6);
    assert_eq!(save.club_cities("ribeirao", 0, 1).items[0].id, 1);
    let city = save.club_cities("  BRASIL ribeirao  ", 0, 1);
    assert_eq!(city.total, 1);
    assert_eq!(city.items[0].detail.as_deref(), Some("Brasil"));
    assert_eq!(save.club_cities("brasil joao", 0, 1).total, 0);
    assert!(stage(&mut save, &[("ground_city", "2")]).is_err());
    stage(&mut save, &[("ground_city", "1")]).unwrap();
    assert!(stage(&mut save, &[("ground_covered", "255")]).is_err());
    stage(
        &mut save,
        &[("ground_covered", "1"), ("ground_heating", "1")],
    )
    .unwrap();
    assert!(
        save.club_changes()
            .iter()
            .any(|change| change.field == "ground_heating"
                && change.ground_clubs == ["Clube A", "Clube B"])
    );
    save.undo_club_field(1, "ground_heating", Some(1)).unwrap();
    assert!(
        save.club_changes()
            .iter()
            .all(|change| change.field != "ground_heating")
    );
    stage(&mut save, &[("ground_heating", "1")]).unwrap();
    let change = save
        .club_changes()
        .into_iter()
        .find(|change| change.field == "ground_city")
        .unwrap();
    assert_eq!(
        (change.before.as_str(), change.after.as_str()),
        ("São João", "Ribeirão Novo")
    );
    assert_eq!(change.ground_clubs, ["Clube A", "Clube B"]);
    assert_eq!(
        save.club_profile(1)
            .unwrap()
            .ground
            .unwrap()
            .detail
            .as_deref(),
        Some("Ribeirão Novo")
    );
    assert_eq!(save.club_stadiums("ribeirao", 0, 10).total, 1);
    let stadium = save.club_stadiums("novo campo", 0, 1);
    assert_eq!(stadium.total, 1);
    assert_eq!(stadium.items[0].id, 1);
    let next_page = save.club_stadiums("novo campo", 1, 1);
    assert_eq!(next_page.total, 1);
    assert!(next_page.items.is_empty());
    save.undo_club_field(0, "ground_city", Some(1)).unwrap();
    assert_eq!(save.club_stadiums("ribeirao", 0, 10).total, 0);
    stage(&mut save, &[("ground_city", "1")]).unwrap();
    assert!(stage(&mut save, &[("transfer_income", "9223372036854775808")]).is_err());
    assert!(stage(&mut save, &[("gate_receipts_month", "2147483648")]).is_err());
    assert!(stage(&mut save, &[("season_ticket_holders", "1201")]).is_err());
    assert!(
        stage(
            &mut save,
            &[("stadium", "0"), ("season_ticket_holders", "1100")],
        )
        .is_err()
    );
    assert!(stage(&mut save, &[("wage_ceiling", "-1")]).is_err());
    assert!(stage(&mut save, &[("top_wage", "-1")]).is_err());
    assert!(stage(&mut save, &[("top_wage", "2147483647")]).is_err());
    stage(
        &mut save,
        &[("alternate_capacity", "950"), ("alternate_seats", "925")],
    )
    .unwrap();
    assert!(save.undo_club_field(0, "capacity", Some(0)).is_err());
    save.undo_club_field(0, "seats", Some(0)).unwrap();
    assert!(save.club_changes().iter().any(|change| {
        change.field == "capacity"
            && change.ground_id == Some(0)
            && change.ground_clubs == ["Clube A", "Clube B"]
    }));
    assert!(
        save.club_profile(1)
            .unwrap()
            .fields
            .iter()
            .any(|field| field.key == "alternate_capacity" && field.value == "950")
    );
    assert!(stage(&mut save, &[("last_position", "51")]).is_err());
    assert!(
        save.stage_club(1, &BTreeMap::from([("last_position".into(), "7".into())]))
            .is_err()
    );
    stage(&mut save, &[("last_position", "7")]).unwrap();
    assert!(save.club_changes().iter().any(|change| {
        change.field == "last_position" && change.before == "6" && change.after == "7"
    }));
    save.undo_club_field(0, "last_position", None).unwrap();
    stage(&mut save, &[("last_position", "8")]).unwrap();
    let profile = save.club_profile(0).unwrap();
    assert_eq!(
        profile
            .last_division_options
            .iter()
            .map(|option| option.id)
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert!(stage(&mut save, &[("last_division", "2")]).is_err());
    assert!(stage(&mut save, &[("last_division", "-1")]).is_err());
    stage(&mut save, &[("last_division", "1")]).unwrap();
    let change = save
        .club_changes()
        .into_iter()
        .find(|row| row.field == "last_division")
        .unwrap();
    assert_eq!(
        (change.before.as_str(), change.after.as_str()),
        ("Liga", "Liga 2")
    );
    save.undo_club_field(0, "last_division", None).unwrap();
    assert!(
        save.club_changes()
            .iter()
            .any(|change| change.field == "last_position" && change.after == "8")
    );
    stage(&mut save, &[("last_division", "1")]).unwrap();
    stage(
        &mut save,
        &[
            ("transfer_expenses_month", "15"),
            ("transfer_income_month", "0"),
            ("transfer_expenses", "625"),
            ("transfer_income", "4200000000"),
            ("transfer_income_last_month", "91"),
            ("gate_receipts_month", "195"),
            ("prize_income", "300"),
            ("dividend_expenses_last_season", "25"),
            ("season_ticket_holders", "1100"),
            ("top_wage", "65"),
            ("wage_ceiling", "145"),
        ],
    )
    .unwrap();
    assert_eq!(
        save.undo_club_field(0, "stadium", None)
            .unwrap_err()
            .field(),
        Some("stadium")
    );
    let reduce_shared_ground = BTreeMap::from([
        ("capacity".to_owned(), "1050".to_owned()),
        ("seats".to_owned(), "1000".to_owned()),
    ]);
    let conflict = save.stage_club(1, &reduce_shared_ground).unwrap_err();
    assert_eq!(conflict.field(), Some("capacity"));
    assert!(conflict.to_string().contains("Clube A"));
    assert!(
        save.club_profile(1)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "seats" && field.value == "800" })
    );
    assert_eq!(
        save.undo_club_field(1, "capacity", Some(1))
            .unwrap_err()
            .field(),
        Some("capacity")
    );
    stage(
        &mut save,
        &[("capacity", "1050"), ("season_ticket_holders", "1000")],
    )
    .unwrap();
    stage(
        &mut save,
        &[("capacity", "1200"), ("season_ticket_holders", "1100")],
    )
    .unwrap();
    save.undo_club_field(0, "transfer_income_month", None)
        .unwrap();
    save.undo_club_field(0, "wage_ceiling", None).unwrap();
    assert!(
        save.club_changes()
            .iter()
            .any(|change| change.field == "top_wage")
    );
    save.undo_club_field(0, "top_wage", None).unwrap();
    stage(&mut save, &[("top_wage", "75")]).unwrap();
    stage(&mut save, &[("wage_ceiling", "150")]).unwrap();
    assert!(stage(&mut save, &[("professional_status", "0")]).is_err());
    assert!(
        save.stage_club(
            1,
            &BTreeMap::from([("professional_status".to_owned(), "1".to_owned())]),
        )
        .is_err()
    );
    stage(&mut save, &[("professional_status", "3")]).unwrap();
    save.undo_club_field(0, "professional_status", None)
        .unwrap();
    stage(&mut save, &[("professional_status", "2")]).unwrap();
    assert!(stage(&mut save, &[("public_listing", "255")]).is_err());
    save.stage_club(
        1,
        &BTreeMap::from([("public_listing".to_owned(), "0".to_owned())]),
    )
    .unwrap();
    save.undo_club_field(1, "public_listing", None).unwrap();
    stage(&mut save, &[("public_listing", "1")]).unwrap();
    let listing = save
        .club_changes()
        .into_iter()
        .find(|change| change.field == "public_listing")
        .unwrap();
    assert_eq!(
        (listing.before.as_str(), listing.after.as_str()),
        ("Não", "Sim")
    );
    assert!(stage(&mut save, &[("match_day", "2")]).is_err());
    stage(&mut save, &[("match_day", "255")]).unwrap();
    save.undo_club_field(0, "match_day", None).unwrap();
    assert!(
        save.club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "match_day" && field.display == "Quinta-feira" })
    );
    stage(&mut save, &[("match_day", "4")]).unwrap();
    let change = save
        .club_changes()
        .into_iter()
        .find(|change| change.field == "transfer_income")
        .unwrap();
    assert_eq!(
        (change.before.as_str(), change.after.as_str()),
        ("807", "4200000000")
    );
    assert!(stage(&mut save, &[("favourite_staff_1", "99")]).is_err());
    assert!(
        stage(
            &mut save,
            &[("favourite_staff_1", "0"), ("favourite_staff_2", "0")],
        )
        .is_err()
    );
    stage(
        &mut save,
        &[("favourite_staff_1", "0"), ("disliked_staff_1", "-1")],
    )
    .unwrap();
    save.undo_club_field(0, "disliked_staff_1", None).unwrap();
    assert!(save.club_changes().iter().any(|change| {
        change.field == "favourite_staff_1"
            && change.before == "Nenhum"
            && change.after == "Jogador"
    }));
    stage(&mut save, &[("disliked_staff_1", "-1")]).unwrap();
    save.stage(0, Abilities { ca: 111, pa: 155 }).unwrap();
    save.export(&copy).unwrap();
    assert!(save.club_changes().is_empty());
    assert_eq!(fs::read(&source).unwrap(), original);

    let mut reopened = Session::open(&copy).unwrap();
    let profile = reopened.club_profile(0).unwrap();
    assert_eq!(profile.name, "União Atlético");
    assert!(profile.fields.iter().any(|field| {
        field.key == "secondary_competition" && field.display == "Copa" && !field.editable
    }));
    assert!(
        !reopened
            .club_profile(1)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "secondary_competition" })
    );
    assert_eq!(reopened.player(0).unwrap().abilities.ca, 111);
    for (key, value) in [
        ("short_name", "A"),
        ("professional_status", "Semiprofissional"),
        ("public_listing", "Sim"),
        ("match_day", "Sexta-feira"),
        ("rival_1", "Clube B"),
        ("favourite_staff_1", "Jogador"),
        ("disliked_staff_1", "Nenhum"),
        ("stadium", "Campo B"),
        ("balance", "-5000"),
        ("expansion", "1500"),
        ("ground_covered", "Sim"),
        ("ground_heating", "Sim"),
        ("transfer_expenses_month", "15"),
        ("transfer_income_month", "84"),
        ("transfer_expenses", "625"),
        ("transfer_income", "4200000000"),
        ("transfer_income_last_month", "91"),
        ("gate_receipts_month", "195"),
        ("prize_income", "300"),
        ("dividend_expenses_last_season", "25"),
        ("top_wage", "75"),
        ("wage_ceiling", "150"),
        ("season_ticket_holders", "1100"),
        ("city", "Ribeirão Novo"),
        ("last_position", "8"),
        ("last_division", "Liga 2"),
    ] {
        assert!(
            profile
                .fields
                .iter()
                .any(|field| field.key == key && field.display == value)
        );
    }

    let index = Index::open(&source).unwrap();
    let mut expected = original.clone();
    let club = index.block("club.dat").unwrap().offset as usize;
    expected[club + 4..club + 55].fill(0);
    put_text(&mut expected, club + 4, b"Uni\xe3o Atl\xe9tico");
    put32(&mut expected, club + 91, 1);
    expected[club + 95] = 8;
    expected[club + 100] = 2;
    expected[club + 114] = 4;
    expected[club + 130] = 1;
    put32(&mut expected, club + 105, 1);
    put32(&mut expected, club + 155, 0);
    put32(&mut expected, club + 167, -1);
    put32(&mut expected, club + 179, 1);
    let finance = index.block("finance.dat").unwrap().offset as usize;
    put_text(&mut expected, finance, &(-5000_i64).to_le_bytes());
    for (offset, amount) in [(40, 91_i64), (112, 15), (272, 625), (280, 4_200_000_000)] {
        put_text(&mut expected, finance + offset, &amount.to_le_bytes());
    }
    for (offset, amount) in [
        (16, 75),
        (20, 150),
        (24, 1100),
        (160, 195),
        (228, 25),
        (328, 300),
    ] {
        put32(&mut expected, finance + offset, amount);
    }
    let stadium = index.block("stadium.dat").unwrap().offset as usize;
    put32(&mut expected, stadium + 60, 950);
    put32(&mut expected, stadium + 78 + 60, 1200);
    put32(&mut expected, stadium + 78 + 68, 1500);
    put32(&mut expected, stadium + 78 + 56, 1);
    expected[stadium + 78 + 76..stadium + 78 + 78].copy_from_slice(&[255, 255]);
    let player = index.block("player.dat").unwrap().offset as usize;
    put_text(&mut expected, player + 5, &[111, 0, 155, 0]);
    assert_eq!(fs::read(copy).unwrap(), expected);
}

#[test]
fn edits_club_match_records_in_place_and_rejects_shared_rows() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let malformed = dir.0.join("malformed.sav");
    let mut clubs = [0; 3 * 581];
    put_text(&mut clubs, 4, b"Clube A");
    put32(&mut clubs, 581, 1);
    put_text(&mut clubs, 585, b"Clube B");
    put32(&mut clubs, 581 + 87, 1);
    put32(&mut clubs, 1162, 2);
    put_text(&mut clubs, 1166, b"Clube C");
    put32(&mut clubs, 1162 + 83, 1);
    put32(&mut clubs, 1162 + 87, 2);
    let mut records = [0; 2 * (8 + 907) + 4 + 3 * 106 + 8];
    for (table, high, low) in [(0, 2500, 1300), (915, 2000, 1500)] {
        put32(&mut records, table, 50);
        put32(&mut records, table + 4, 1);
        records[table + 8] = 3;
        records[table + 15] = 10;
        if table == 0 {
            put_text(&mut records, table + 13, &2001_u16.to_le_bytes());
            put_text(&mut records, table + 20, &2001_u16.to_le_bytes());
        }
        for (field, attendance) in [(14, high), (84, low)] {
            let offset = table + 8 + field;
            put32(&mut records, offset, attendance);
            put_text(&mut records, offset + 4, &[30, 0, 0xd2, 7, 0, 0, 0, 0]);
            put32(&mut records, offset + 25, 1);
        }
        put32(&mut records, table + 8 + 119, 1700);
        if table == 0 {
            put_text(&mut records, table + 8 + 123, &2001_u16.to_le_bytes());
        }
        let gate = table + 8 + 49;
        put32(&mut records, gate, 40_000);
        records.copy_within(table + 8 + 18..table + 8 + 49, gate + 4);
        let spending = table + 8 + 869;
        put32(&mut records, spending, 60_000);
        if table == 0 {
            put_text(&mut records, spending + 4, &2001_u16.to_le_bytes());
        }
        put32(&mut records, spending + 6, -1);
        for (field, score) in [(125, [4, 1]), (187, [0, 2]), (249, [3, 3])] {
            let fixture = table + 8 + field;
            put_text(&mut records, fixture, &[30, 0, 0xd2, 7, 0, 0, 0, 0]);
            put32(&mut records, fixture + 21, 1);
            put_text(&mut records, fixture + 25, &score);
        }
        for (field, count) in [(280, 4), (320, 6)] {
            let sequence = table + 8 + field;
            put32(&mut records, sequence, count);
            put_text(&mut records, sequence + 4, &[10, 0, 0xd2, 7, 0, 0, 0, 0]);
            put_text(&mut records, sequence + 12, &[30, 0, 0xd2, 7, 0, 0, 0, 0]);
        }
        let scorer = table + 8 + 360;
        records[scorer] = 7;
        records[table + 8 + 470] = u8::MAX;
        put32(&mut records, scorer + 5, -1);
        put32(&mut records, scorer + 9, -1);
        put_text(&mut records, scorer + 17, &[4, 0, 0xc6, 7, 0, 0, 0, 0]);
        put_text(&mut records, scorer + 25, &2002_i16.to_le_bytes());
        let match_goals = table + 8 + 414;
        records[match_goals] = 2;
        records.copy_within(scorer + 1..scorer + 25, match_goals + 1);
        records.copy_within(table + 8 + 125..table + 8 + 156, match_goals + 25);
        let discipline = table + 8 + 555;
        put_text(&mut records, discipline, &[1, 1]);
        records.copy_within(scorer + 1..scorer + 25, discipline + 2);
        put_text(&mut records, discipline + 26, &2002_i16.to_le_bytes());
        let rating = table + 8 + 497;
        let average = if table == 0 { 8.5_f32 } else { f32::NAN };
        put_text(&mut records, rating, &average.to_le_bytes());
        records.copy_within(scorer + 1..scorer + 25, rating + 4);
        records[rating + 28] = 12;
        put_text(&mut records, rating + 29, &2002_i16.to_le_bytes());
        let youngest = table + 8 + 635;
        records.copy_within(scorer + 17..scorer + 25, youngest);
        records.copy_within(scorer + 1..scorer + 25, youngest + 8);
        records.copy_within(table + 8 + 125..table + 8 + 156, youngest + 32);
        let purchase = table + 8 + 787;
        put32(&mut records, purchase, 700_000);
        records.copy_within(scorer + 1..scorer + 25, purchase + 4);
        put32(&mut records, purchase + 28, 1);
        put_text(&mut records, purchase + 32, &[20, 0, 0xd2, 7, 0, 0, 0, 0]);
        records[purchase + 40] = 4;
        put32(&mut records, table + 8 + 828, -1);
        let career = table + 8 + 583;
        put_text(&mut records, career, &733_i16.to_le_bytes());
        records.copy_within(scorer + 1..scorer + 25, career + 2);
        put_text(&mut records, table + 8 + 609, &(-1_i16).to_le_bytes());
    }
    let links = 1834;
    put32(&mut records, links - 4, 3);
    records[links + 17] = 3;
    put32(&mut records, links + 20, 5102);
    put32(&mut records, links + 106, -1);
    put32(&mut records, links + 110, -1);
    put32(&mut records, links + 212, -1);
    put32(&mut records, links + 216, -1);
    put32(&mut records, links + 318, 5);
    let mut staff = [0; 3 * 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    put_text(&mut staff, 16, &[4, 0, 0xc6, 7, 0, 0, 0, 0]);
    put32(&mut staff, 110, 1);
    put32(&mut staff, 110 + 97, -1);
    put32(&mut staff, 220, 2);
    put32(&mut staff, 224, 1);
    put32(&mut staff, 228, -1);
    put32(&mut staff, 232, -1);
    put_text(&mut staff, 236, &[8, 0, 0xc7, 7, 0, 0, 0, 0]);
    put32(&mut staff, 220 + 97, 1);
    let mut player = [0; 2 * 70];
    put32(&mut player, 70, 1);
    let mut name = [0; 2 * 60];
    put_text(&mut name, 0, b"Jogador");
    put_text(&mut name, 60, b"\xcdris");
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put_text(&mut general, 3944, &[39, 0, 0xd2, 7, 0, 0, 0, 0]);
    let mut competition = [0; 3 * 107];
    put_text(&mut competition, 4, b"Liga de teste");
    put32(&mut competition, 107, 1);
    put_text(&mut competition, 107 + 4, b"Outra divis\xe3o");
    put32(&mut competition, 214, 2);
    put_text(&mut competition, 214 + 4, b"Liga estrangeira");
    put32(&mut competition, 214 + 93, 1);
    let save_bytes = |records: &[u8]| {
        container(&[
            ("club.dat", &clubs),
            ("nat_club.dat", &[]),
            ("club_comp.dat", &competition),
            ("club records.dat", records),
            ("general.dat", &general),
            ("staff.dat", &staff),
            ("player.dat", &player),
            ("first_names.dat", &name),
            ("second_names.dat", &[]),
            ("common_names.dat", &[]),
        ])
    };
    let original = save_bytes(&records);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let fields = save.club_profile(0).unwrap().fields;
    assert!(fields.iter().any(|field| {
        field.key == "record_financial_transfer_spent"
            && field.value == "60000"
            && field.detail.as_deref() == Some("Temporada de 2001")
    }));
    assert!(fields.iter().any(|field| {
        field.key == "record_player_youngest"
            && field.display == "Jogador"
            && field.detail.as_deref() == Some("12 anos · 31/01/2002 · Clube B")
    }));
    assert!(
        fields.iter().any(|field| {
            field.key == "record_transfer_club_paid" && field.display == "Clube B"
        })
    );
    assert!(fields.iter().any(|field| {
        field.key == "record_player_rating" && field.value == "8.5" && field.display == "8,5"
    }));
    assert!(
        !fields
            .iter()
            .any(|field| field.key == "season_player_rating")
    );
    assert!(fields.iter().any(|field| {
        field.key == "record_player_record_match_goals"
            && field.value == "2"
            && field.max == Some(4)
            && field.detail.as_deref() == Some("31/01/2002 · Clube B")
    }));
    assert!(fields.iter().any(|field| {
        field.key == "record_player_record_career_league_apps" && field.value == "733"
    }));
    assert!(fields.iter().any(|field| {
        field.key == "record_attendance_high"
            && field.value == "2500"
            && field.detail.as_deref() == Some("31/01/2002 · Clube B")
    }));
    let change = |save: &mut Session, field: &str, value: &str| {
        save.stage_club(0, &BTreeMap::from([(field.to_owned(), value.to_owned())]))
    };
    assert!(fields.iter().any(|field| {
        field.key == "record_league_place_best"
            && field.value == "4"
            && field.detail.as_deref() == Some("Liga de teste · Temporada de 2001")
    }));
    assert!(change(&mut save, "record_league_place_best", "12").is_err());
    let best_competition = "record_league_place_best_competition";
    assert!(change(&mut save, best_competition, "2").is_err());
    assert!(change(&mut save, best_competition, "3").is_err());
    assert!(change(&mut save, "season_league_place_best_competition", "1").is_err());
    change(&mut save, best_competition, "1").unwrap();
    change(&mut save, "record_league_place_best", "12").unwrap();
    assert!(save.undo_club_field(0, best_competition, None).is_err());
    save.undo_club_field(0, "record_league_place_best", None)
        .unwrap();
    save.undo_club_field(0, best_competition, None).unwrap();
    assert!(change(&mut save, "record_league_place_best_year", "0").is_err());
    assert!(change(&mut save, "record_league_place_best_year", "2003").is_err());
    assert!(change(&mut save, "season_league_place_best_year", "2001").is_err());
    assert!(change(&mut save, "season_league_place_worst", "0").is_err());
    assert!(change(&mut save, "season_league_place_worst", "257").is_err());
    change(&mut save, "season_league_place_worst", "13").unwrap();
    save.undo_club_field(0, "season_league_place_worst", None)
        .unwrap();
    assert!(save.club_changes().is_empty());
    assert!(fields.iter().any(|field| {
        field.key == "record_attendance_average"
            && field.detail.as_deref() == Some("Temporada de 2001")
            && field.editable
    }));
    assert!(change(&mut save, "season_attendance_average", "2147483647").is_err());
    change(&mut save, "season_attendance_average", "1850").unwrap();
    save.undo_club_field(0, "season_attendance_average", None)
        .unwrap();
    assert!(save.club_changes().is_empty());
    assert!(save.export(&copy).is_err());
    assert!(!copy.exists());
    change(&mut save, "record_league_place_best", "5").unwrap();
    change(&mut save, best_competition, "1").unwrap();
    change(&mut save, "record_league_place_best_year", "1999").unwrap();
    change(&mut save, "record_league_place_worst_year", "1998").unwrap();
    save.undo_club_field(0, "record_league_place_worst_year", None)
        .unwrap();
    let profile = save.club_profile(0).unwrap();
    assert!(profile.fields.iter().any(|field| {
        field.key == "record_league_place_best"
            && field.value == "5"
            && field.detail.as_deref() == Some("Outra divisão · Temporada de 1999")
    }));
    assert!(profile.fields.iter().any(|field| {
        field.key == "record_league_place_worst_year"
            && field.value == "2001"
            && field.max == Some(2002)
    }));
    change(&mut save, "season_league_place_worst", "13").unwrap();
    change(&mut save, "season_attendance_average", "1900").unwrap();
    change(&mut save, "record_attendance_average", "2200").unwrap();
    assert!(change(&mut save, "record_attendance_average_year", "2003").is_err());
    assert!(change(&mut save, "record_financial_transfer_received_year", "2000").is_err());
    assert!(change(&mut save, "season_financial_transfer_spent_year", "2000").is_err());
    change(&mut save, "record_attendance_average_year", "2000").unwrap();
    change(&mut save, "record_financial_transfer_spent_year", "1999").unwrap();
    save.undo_club_field(0, "record_financial_transfer_spent_year", None)
        .unwrap();
    change(&mut save, "record_financial_transfer_spent_year", "1998").unwrap();
    let profile = save.club_profile(0).unwrap();
    assert!(profile.fields.iter().any(|field| {
        field.key == "record_attendance_average"
            && field.value == "2200"
            && field.detail.as_deref() == Some("Temporada de 2000")
    }));
    assert!(change(&mut save, "season_attendance_high", "1499").is_err());
    assert!(change(&mut save, "record_attendance_low", "-2").is_err());
    assert!(change(&mut save, "record_score_win", "1-4").is_err());
    assert!(change(&mut save, "record_score_loss", "2–2").is_err());
    assert!(change(&mut save, "season_score_league_goals", "128-0").is_err());
    assert!(change(&mut save, "season_score_league_win", "6-0").is_err());
    assert!(change(&mut save, "season_score_league_win_date", "2002-02-01").is_err());
    assert!(change(&mut save, "season_score_league_win_opponent", "2").is_err());
    for invalid in ["0", "-1", "3"] {
        assert!(change(&mut save, "record_score_win_opponent", invalid).is_err());
    }
    assert!(change(&mut save, "record_score_win_date", "2002-02-29").is_err());
    assert!(change(&mut save, "record_score_win_date", "2002-02-10").is_err());
    assert!(change(&mut save, "record_sequence_wins", "0").is_err());
    assert!(change(&mut save, "record_sequence_wins", "7").is_err());
    assert!(change(&mut save, "record_sequence_wins_start", "2002-02-01").is_err());
    assert!(change(&mut save, "record_sequence_wins_end", "2002-02-10").is_err());
    assert!(change(&mut save, "record_sequence_losses", "4").is_err());
    assert_eq!(save.club_record_players("iris", 0, 1).items[0].id, 2);
    assert!(change(&mut save, "record_player_holder_goals", "1").is_err());
    assert!(change(&mut save, "record_player_record_goals", "128").is_err());
    assert!(change(&mut save, "season_player_record_match_goals", "5").is_err());
    assert!(change(&mut save, "record_player_record_match_goals", "0").is_err());
    assert!(change(&mut save, "record_player_discipline_yellow", "128").is_err());
    assert!(change(&mut save, "record_player_discipline_red", "-1").is_err());
    assert!(change(&mut save, "record_player_rating", "10.01").is_err());
    assert!(change(&mut save, "record_player_rating", "NaN").is_err());
    assert!(change(&mut save, "record_player_rating_apps", "128").is_err());
    assert!(change(&mut save, "season_player_holder_rating", "2").is_err());
    assert!(change(&mut save, "record_transfer_club_paid", "0").is_err());
    assert!(change(&mut save, "record_transfer_date_paid", "2002-02-12").is_err());
    assert!(change(&mut save, "record_transfer_fee_received", "100").is_err());
    assert!(change(&mut save, "record_player_oldest", "2").is_err());
    assert!(change(&mut save, "record_financial_transfer_received", "20000").is_err());
    assert!(change(&mut save, "record_financial_gate", "-1").is_err());
    assert!(change(&mut save, "record_attendance_high_opponent", "0").is_err());
    assert!(change(&mut save, "record_attendance_low_date", "2002-02-10").is_err());
    assert!(change(&mut save, "season_financial_gate_opponent", "-1").is_err());
    assert!(
        change(
            &mut save,
            "record_player_record_career_league_apps",
            "32768"
        )
        .is_err()
    );
    assert!(change(&mut save, "record_player_record_career_league_goals", "600").is_err());
    assert!(change(&mut save, "record_player_record_assists", "5").is_err());
    change(&mut save, "record_attendance_high", "2600").unwrap();
    change(&mut save, "record_attendance_high_date", "2002-02-02").unwrap();
    change(&mut save, "season_attendance_low", "1400").unwrap();
    save.undo_club_field(0, "season_attendance_low", None)
        .unwrap();
    change(&mut save, "season_attendance_low_opponent", "2").unwrap();
    change(&mut save, "season_attendance_high", "2200").unwrap();
    change(&mut save, "record_score_win", "5 - 1").unwrap();
    change(&mut save, "record_score_loss", "1-6").unwrap();
    change(&mut save, "season_score_league_goals", "4–4").unwrap();
    save.undo_club_field(0, "record_score_loss", None).unwrap();
    change(&mut save, "record_score_win_date", "2002-02-01").unwrap();
    change(&mut save, "season_score_league_goals_date", "2002-01-29").unwrap();
    save.undo_club_field(0, "season_score_league_goals_date", None)
        .unwrap();
    change(&mut save, "season_score_league_goals_date", "2002-02-02").unwrap();
    change(&mut save, "record_score_win_opponent", "2").unwrap();
    change(&mut save, "season_score_league_goals_opponent", "2").unwrap();
    save.undo_club_field(0, "season_score_league_goals_opponent", None)
        .unwrap();
    let fields = save.club_profile(0).unwrap().fields;
    assert!(fields.iter().any(|field| {
        field.key == "record_score_win"
            && field.value == "5–1"
            && field.detail.as_deref() == Some("01/02/2002 · Clube C")
    }));
    assert!(fields.iter().any(|field| {
        field.key == "season_score_league_goals_date"
            && field.value == "2002-02-02"
            && field.control == "date"
    }));
    change(&mut save, "record_sequence_wins", "5").unwrap();
    change(&mut save, "record_sequence_wins_start", "2002-01-10").unwrap();
    change(&mut save, "record_sequence_wins_end", "2002-02-03").unwrap();
    save.undo_club_field(0, "record_sequence_wins_start", None)
        .unwrap();
    change(&mut save, "record_player_holder_goals", "2").unwrap();
    change(&mut save, "record_player_record_goals", "11").unwrap();
    change(&mut save, "season_player_holder_goals", "2").unwrap();
    save.undo_club_field(0, "season_player_holder_goals", None)
        .unwrap();
    change(&mut save, "record_player_record_career_league_apps", "812").unwrap();
    change(&mut save, "record_player_holder_career_league_apps", "2").unwrap();
    change(&mut save, "season_player_record_match_goals", "3").unwrap();
    change(&mut save, "season_player_holder_match_goals", "2").unwrap();
    change(&mut save, "record_player_discipline_yellow", "4").unwrap();
    change(&mut save, "record_player_discipline_red", "2").unwrap();
    change(&mut save, "record_player_holder_discipline", "2").unwrap();
    save.undo_club_field(0, "record_player_discipline_red", None)
        .unwrap();
    change(&mut save, "record_player_rating", "9,25").unwrap();
    change(&mut save, "record_player_rating_apps", "32").unwrap();
    change(&mut save, "record_player_holder_rating", "2").unwrap();
    change(&mut save, "record_transfer_fee_paid", "1200000").unwrap();
    change(&mut save, "record_transfer_holder_paid", "2").unwrap();
    change(&mut save, "record_transfer_date_paid", "2002-01-22").unwrap();
    change(&mut save, "record_player_youngest", "2").unwrap();
    change(&mut save, "record_financial_gate", "50000").unwrap();
    change(&mut save, "record_financial_gate_opponent", "2").unwrap();
    change(&mut save, "season_financial_gate_date", "2002-02-03").unwrap();
    change(&mut save, "season_financial_gate_opponent", "2").unwrap();
    save.undo_club_field(0, "season_financial_gate_opponent", None)
        .unwrap();
    let fields = save.club_profile(0).unwrap().fields;
    for (key, detail) in [
        ("record_attendance_high", "02/02/2002 · Clube B"),
        ("season_attendance_low", "31/01/2002 · Clube C"),
        ("record_financial_gate", "31/01/2002 · Clube C"),
        ("season_financial_gate", "03/02/2002 · Clube B"),
    ] {
        assert!(
            fields
                .iter()
                .any(|field| field.key == key && field.detail.as_deref() == Some(detail))
        );
    }
    change(&mut save, "season_financial_transfer_spent", "80000").unwrap();
    let changes = save.club_changes();
    assert_eq!(changes.len(), 38);
    assert!(changes.iter().any(|change| {
        change.field == best_competition
            && change.before == "Liga de teste"
            && change.after == "Outra divisão"
    }));
    assert!(changes.iter().any(|change| {
        change.field == "record_league_place_best_year"
            && change.before == "2001"
            && change.after == "1999"
    }));
    assert!(changes.iter().any(|change| {
        change.field == "record_score_win" && change.before == "4–1" && change.after == "5–1"
    }));
    assert!(changes.iter().any(|change| {
        change.field == "record_score_win_date"
            && change.before == "2002-01-31"
            && change.after == "2002-02-01"
    }));
    assert!(changes.iter().any(|change| {
        change.field == "record_score_win_opponent"
            && change.before == "Clube B"
            && change.after == "Clube C"
    }));
    assert!(changes.iter().any(|change| {
        change.field == "record_player_holder_goals"
            && change.before == "Jogador"
            && change.after == "Íris"
    }));
    save.export(&copy).unwrap();
    let mut expected = original.clone();
    let offset = Index::open(&source)
        .unwrap()
        .block("club records.dat")
        .unwrap()
        .offset as usize;
    put32(&mut expected, offset + 8 + 14, 2600);
    put32(&mut expected, offset + 915 + 8 + 14, 2200);
    put_text(
        &mut expected,
        offset + 8 + 18,
        &[32, 0, 0xd2, 7, 0, 0, 0, 0],
    );
    put32(&mut expected, offset + 915 + 8 + 88 + 21, 2);
    put32(&mut expected, offset + 8 + 53 + 21, 2);
    put_text(
        &mut expected,
        offset + 915 + 8 + 53,
        &[33, 0, 0xd2, 7, 0, 0, 0, 0],
    );
    put_text(&mut expected, offset + 8 + 125 + 25, &[5, 1]);
    put32(&mut expected, offset + 8 + 125 + 21, 2);
    put_text(&mut expected, offset + 915 + 8 + 249 + 25, &[4, 4]);
    put_text(
        &mut expected,
        offset + 8 + 125,
        &[31, 0, 0xd2, 7, 0, 0, 0, 0],
    );
    put_text(
        &mut expected,
        offset + 915 + 8 + 249,
        &[32, 0, 0xd2, 7, 0, 0, 0, 0],
    );
    put32(&mut expected, offset + 8 + 280, 5);
    put_text(
        &mut expected,
        offset + 8 + 280 + 12,
        &[33, 0, 0xd2, 7, 0, 0, 0, 0],
    );
    expected[offset + 8 + 360] = 11;
    let career = offset + 8 + 583;
    put_text(&mut expected, career, &812_i16.to_le_bytes());
    put_text(&mut expected, career + 2, &staff[224..236]);
    put32(&mut expected, career + 14, 2);
    put_text(&mut expected, career + 18, &staff[236..244]);
    put_text(&mut expected, offset + 8 + 361, &staff[224..236]);
    put32(&mut expected, offset + 8 + 373, 2);
    put_text(&mut expected, offset + 8 + 377, &staff[236..244]);
    let match_goals = offset + 915 + 8 + 414;
    expected[match_goals] = 3;
    expected.copy_within(career + 2..career + 26, match_goals + 1);
    let discipline = offset + 8 + 555;
    expected[discipline] = 4;
    expected.copy_within(career + 2..career + 26, discipline + 2);
    let rating = offset + 8 + 497;
    put_text(&mut expected, rating, &9.25_f32.to_le_bytes());
    expected.copy_within(career + 2..career + 26, rating + 4);
    expected[rating + 28] = 32;
    let purchase = offset + 8 + 787;
    put32(&mut expected, purchase, 1_200_000);
    expected.copy_within(career + 2..career + 26, purchase + 4);
    expected[purchase + 32] = 21;
    let youngest = offset + 8 + 635;
    put_text(&mut expected, youngest, &staff[236..244]);
    expected.copy_within(career + 2..career + 26, youngest + 8);
    put32(&mut expected, offset + 8 + 49, 50_000);
    put32(&mut expected, offset + 915 + 8 + 869, 80_000);
    put_text(&mut expected, offset + 8 + 123, &2000_u16.to_le_bytes());
    put_text(&mut expected, offset + 8 + 873, &1998_u16.to_le_bytes());
    put32(&mut expected, offset + 8 + 119, 2200);
    put32(&mut expected, offset + 915 + 8 + 119, 1900);
    put32(&mut expected, offset + links + 20, 5702);
    expected[offset + 8] = 4;
    put32(&mut expected, offset + 8 + 1, 1);
    put_text(&mut expected, offset + 8 + 5, &1999_u16.to_le_bytes());
    expected[offset + 915 + 15] = 12;
    assert_eq!(fs::read(&source).unwrap(), original);
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let mut reopened = Session::open(&copy).unwrap();
    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| {
                field.key == "record_financial_transfer_spent_year" && field.value == "1998"
            })
    );
    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "record_league_place_best_year" && field.value == "1999" })
    );
    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| {
                field.key == best_competition
                    && field.value == "1"
                    && field.display == "Outra divisão"
            })
    );
    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| {
                field.key == "season_attendance_average" && field.value == "1900" && field.editable
            })
    );
    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| { field.key == "season_attendance_high" && field.value == "2200" })
    );

    assert!(
        reopened
            .club_profile(0)
            .unwrap()
            .fields
            .iter()
            .any(|field| {
                field.key == "record_score_win"
                    && field.value == "5–1"
                    && field.detail.as_deref() == Some("01/02/2002 · Clube C")
            })
    );

    put32(&mut records, links + 106, 0);
    fs::write(&malformed, save_bytes(&records)).unwrap();
    let mut rejected = Session::open(&malformed).unwrap();
    assert!(change(&mut rejected, "record_attendance_high", "2700").is_err());
    assert!(change(&mut rejected, "record_attendance_high_date", "2002-02-01").is_err());
    assert!(change(&mut rejected, "record_score_win_date", "2002-02-01").is_err());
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
    clubs[215..415].fill(255);
    put32(&mut clubs, 215, 0);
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
    put32(&mut tactics, 12 + 2, 0);
    put32(&mut tactics, 12 + 86, 0);
    put32(&mut tactics, 12 + 90, 1);
    let mut general = [0; 4007 + 3 * 79];
    put_text(&mut general, 3944, &today);
    general[4007..].fill(255);
    put32(&mut general, 4003, 3);
    put32(&mut general, 4007, 0);
    let mut contract = [0; 8 + 80];
    put32(&mut contract, 4, 1);
    contract[8 + 53] = 2;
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
        ("contract.dat", &contract),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert!(save.stage_call_up(101, 2).is_err());
    let player = save.player(100).unwrap();
    let abilities = player.abilities;
    let squad = save.squad_state(player);
    assert_eq!(squad.club_team, Some(1));
    assert_eq!(save.roster_team_destination(player), Some(2));
    assert!(save.stage_roster_team_move(100, 1, 2).is_err());
    assert!(save.stage_roster_team_move(100, 0, 3).is_err());
    save.stage_player_profile(
        100,
        ProfileEdit {
            abilities,
            names: ["", "", ""],
            birth_date: "",
            nationalities: ["Franca", ""],
            international: None,
            attributes: &[],
            preferences: None,
            squad_state: Some(SquadState {
                morale: 10,
                ..squad
            }),
            suspensions: None,
            new_suspension: None,
            contract: None,
            trial_end: None,
            loan_end: None,
            loan_recall: false,
            loan_options: Default::default(),
            new_loan: None,
            release_compensation: None,
            transfer: None,
        },
    )
    .unwrap();
    save.stage_roster_team_move(100, 0, 2).unwrap();
    assert!(save.stage_roster_team_move(100, 0, 2).is_err());
    let player = save.player(100).unwrap();
    assert_eq!(save.roster_team_destination(player), Some(1));
    assert_eq!(save.players_in_squad("", Some(0), Some(2), 0, 50).total, 1);
    save.stage_roster_team_move(100, 0, 1).unwrap();
    let player = save.player(100).unwrap();
    let pending = save.pending_squad_state(player).unwrap();
    assert_eq!((pending.club_team, pending.morale), (Some(1), 10));
    save.stage_roster_team_move(100, 0, 2).unwrap();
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
    let staff = index.block("staff.dat").unwrap().offset as usize;
    assert_eq!(bytes[staff + 94], 2);
    let tactic_offset = index.block("tactics.dat").unwrap().offset as usize;
    let mut expected_tactics = tactics;
    put32(&mut expected_tactics, 12 + 2, -1);
    put32(&mut expected_tactics, 12 + 86, 1);
    put32(&mut expected_tactics, 12 + 90, -1);
    assert_eq!(bytes[tactic_offset..][..tactics.len()], expected_tactics);
    let saved = &bytes[block.offset as usize..][..block.size as usize];
    assert_eq!(&saved[headers_start + 10..records_start], &[3, 1]);
    assert_eq!(&saved[records_start..records_start + 8], &match_day);
    assert_eq!(saved[records_start + 8], 0);
    assert_eq!(&saved[records_start + 9..records_start + 17], &match_day);
    assert_eq!(saved[records_start + 17], 1);
    assert_eq!(&saved[records_start + 18..], b"sufixo");
    assert_eq!(fs::read(&source).unwrap(), original);

    let legacy_source = dir.0.join("localized.sav");
    let legacy_copy = dir.0.join("malformed.sav");
    let mut legacy = original.clone();
    let staff = Index::read(Cursor::new(&legacy), legacy.len() as u64)
        .unwrap()
        .block("staff.dat")
        .unwrap()
        .offset as usize;
    legacy[staff + 94] = (legacy[staff + 94] & !3) | 3;
    fs::write(&legacy_source, &legacy).unwrap();
    let mut legacy_session = Session::open(&legacy_source).unwrap();
    let player = legacy_session.player(100).unwrap();
    let mut abilities = player.abilities;
    assert_eq!(legacy_session.roster_team_destination(player), None);
    assert!(legacy_session.stage_roster_team_move(100, 0, 1).is_err());
    abilities.ca += 1;
    legacy_session.stage(100, abilities).unwrap();
    legacy_session.export(&legacy_copy).unwrap();
    assert_eq!(
        fs::read(legacy_copy).unwrap()[staff + 94],
        legacy[staff + 94]
    );
    assert_eq!(fs::read(legacy_source).unwrap(), legacy);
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

#[test]
fn stadium_changes_validate_saved_and_prepared_tickets() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut clubs = [0; 3 * 581];
    let mut finances = [0; 3 * 359];
    for (id, name, ground, tickets) in [
        (0, b"Clube A", 0, 800),
        (1, b"Clube B", 0, 1100),
        (2, b"Clube C", 1, 650),
    ] {
        let club = id * 581;
        put32(&mut clubs, club, id as i32);
        put_text(&mut clubs, club + 4, name);
        put32(&mut clubs, club + 105, ground);
        put32(&mut finances, id * 359 + 8, id as i32);
        put32(&mut finances, id * 359 + 24, tickets);
    }
    let mut stadiums = [0; 2 * 78];
    put_text(&mut stadiums, 4, b"Campo A");
    put32(&mut stadiums, 60, 1200);
    put32(&mut stadiums, 78, 1);
    put_text(&mut stadiums, 82, b"Campo B");
    put32(&mut stadiums, 78 + 60, 600);
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let player = [0; 70];
    let mut name = [0; 60];
    put_text(&mut name, 0, b"Jogador");
    let original = container(&[
        ("club.dat", &clubs),
        ("nat_club.dat", &[]),
        ("finance.dat", &finances),
        ("stadium.dat", &stadiums),
        ("staff.dat", &staff),
        ("player.dat", &player),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let stage = |save: &mut Session, club, fields: &[(&str, &str)]| {
        save.stage_club(
            club,
            &fields
                .iter()
                .map(|&(key, value)| (key.into(), value.into()))
                .collect(),
        )
    };
    let err = stage(&mut save, 0, &[("capacity", "1000")]).unwrap_err();
    assert_eq!(err.field(), Some("capacity"));
    assert!(err.to_string().contains("Clube B"));
    assert_eq!(
        stage(&mut save, 0, &[("stadium", "1")])
            .unwrap_err()
            .field(),
        Some("stadium")
    );
    assert!(save.club_changes().is_empty());

    stage(
        &mut save,
        0,
        &[("stadium", "1"), ("season_ticket_holders", "550")],
    )
    .unwrap();
    assert!(
        save.undo_club_field(0, "season_ticket_holders", None)
            .is_err()
    );
    stage(&mut save, 0, &[("capacity", "900")]).unwrap();
    save.undo_club_field(0, "season_ticket_holders", None)
        .unwrap();
    assert!(save.undo_club_field(0, "capacity", Some(1)).is_err());
    save.undo_club_field(0, "stadium", None).unwrap();
    save.undo_club_field(0, "capacity", Some(1)).unwrap();
    assert!(save.club_changes().is_empty());

    stage(&mut save, 2, &[("ground_heating", "1")]).unwrap();
    assert!(stage(&mut save, 2, &[("capacity", "590")]).is_err());
    save.undo_club_field(2, "ground_heating", Some(1)).unwrap();
    assert!(save.club_changes().is_empty());
    stage(&mut save, 0, &[("capacity", "1150")]).unwrap();
    let output = dir.0.join("copy.sav");
    save.export(&output).unwrap();
    let mut copy = Session::open(&output).unwrap();
    let fields = copy.club_profile(1).unwrap().fields;
    assert!(
        fields
            .iter()
            .any(|field| field.key == "capacity" && field.value == "1150")
    );
    assert!(
        fields
            .iter()
            .any(|field| field.key == "season_ticket_holders" && field.value == "1100")
    );
    assert_eq!(fs::read(&source).unwrap(), original);
}

#[test]
fn moves_the_venue_row_with_a_stadium_city_in_another_country() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let output = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    let mut stadiums = [0; 3 * 78];
    for (id, (name, city, capacity)) in [
        (b"Campo A", 0, 30_000),
        (b"Campo B", 1, 40_000),
        (b"Campo C", 1, 20_000),
    ]
    .into_iter()
    .enumerate()
    {
        let offset = id * 78;
        put32(&mut stadiums, offset, id as i32);
        put_text(&mut stadiums, offset + 4, name);
        put32(&mut stadiums, offset + 56, city);
        put32(&mut stadiums, offset + 60, capacity);
    }
    let mut cities = [0; 112];
    put_text(&mut cities, 4, b"Cidade A");
    put32(&mut cities, 56, 1);
    put_text(&mut cities, 60, b"Cidade B");
    put32(&mut cities, 87, 1);
    let mut nations = [0; 580];
    put_text(&mut nations, 4, b"Pais A");
    put32(&mut nations, 113, 2);
    put32(&mut nations, 290, 1);
    put_text(&mut nations, 294, b"Pais B");
    put32(&mut nations, 290 + 113, 4);
    put32(&mut nations, 290 + 128, 1);
    nations[290 + 284] = 1;
    let mut venues = Vec::new();
    for number in [30_i32, 1, 0, 2001 << 16, 0, 30, 3] {
        venues.extend(number.to_le_bytes());
    }
    venues.push(1);
    for number in [0_i32, 2, 1, 0, 1, 4, 1, 1, 1, 4, 0, 2, -1] {
        venues.extend(number.to_le_bytes());
    }
    let mut general = [0; 4000];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, 2003 << 16);
    let mut database = [0; 879];
    put_text(&mut database, 812, b"club_comp_history.dat");
    put32(&mut database, 867, 1);
    let mut competition = [0; 107];
    put_text(&mut competition, 4, b"Liga");
    let mut history = [255; 26];
    put32(&mut history, 0, 50);
    put32(&mut history, 4, 0);
    put_text(&mut history, 8, &2000_i16.to_le_bytes());
    put32(&mut history, 10, 0);
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let original = container(&[
        ("club.dat", &club),
        ("nat_club.dat", &[]),
        ("stadium.dat", &stadiums),
        ("city.dat", &cities),
        ("nation.dat", &nations),
        ("Stadium.tmp", &venues),
        ("general.dat", &general),
        ("index.dat", &database),
        ("club_comp.dat", &competition),
        ("club_comp_history.dat", &history),
        ("staff.dat", &staff),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &[0; 60]),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let edit = BTreeMap::from([("ground_city".into(), "1".into())]);
    save.stage_club(0, &edit).unwrap();
    save.undo_club_field(0, "ground_city", Some(0)).unwrap();
    assert!(save.club_changes().is_empty());
    save.stage_club(0, &edit).unwrap();
    save.export(&output).unwrap();

    let index = Index::read(Cursor::new(&original), original.len() as u64).unwrap();
    let stadium = index.block("stadium.dat").unwrap().offset as usize;
    let table = index.block("Stadium.tmp").unwrap().offset as usize + 29;
    let mut expected = original.clone();
    put32(&mut expected, stadium + 56, 1);
    for (i, number) in [1, 4, 1, 1, 1, 4, 0, 0, 1, 4, 0, 2].into_iter().enumerate() {
        put32(&mut expected, table + i * 4, number);
    }
    assert_eq!(fs::read(&output).unwrap(), expected);
    assert_eq!(fs::read(&source).unwrap(), original);

    let duplicate_source = dir.0.join("duplicate-venue.sav");
    let duplicate_output = dir.0.join("duplicate-copy.sav");
    let mut duplicate = original.clone();
    put32(&mut duplicate, table + 44, 0);
    fs::write(&duplicate_source, &duplicate).unwrap();
    let mut inconsistent = Session::open(&duplicate_source).unwrap();
    inconsistent.stage_club(0, &edit).unwrap();
    assert!(inconsistent.export(&duplicate_output).is_err());
    assert!(!duplicate_output.exists());
    assert!(fs::read_dir(&dir.0).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".cm-save-")
    }));
    assert_eq!(fs::read(duplicate_source).unwrap(), duplicate);
    assert!(!inconsistent.club_changes().is_empty());

    let resized_output = dir.0.join("localized.sav");
    let mut moved = Session::open(&output).unwrap();
    moved
        .stage_club(0, &BTreeMap::from([("capacity".into(), "45000".into())]))
        .unwrap();
    moved.export(&resized_output).unwrap();
    let mut resized = expected.clone();
    put32(&mut resized, stadium + 60, 45_000);
    for (i, number) in [1, 4, 0, 0, 1, 4, 1, 1, 1, 4, 0, 2].into_iter().enumerate() {
        put32(&mut resized, table + i * 4, number);
    }
    assert_eq!(fs::read(resized_output).unwrap(), resized);
    assert_eq!(fs::read(output).unwrap(), expected);

    let reduced_output = dir.0.join("malformed.sav");
    moved
        .stage_club(0, &BTreeMap::from([("capacity".into(), "4999".into())]))
        .unwrap();
    moved.export(&reduced_output).unwrap();
    let reduced = fs::read(&reduced_output).unwrap();
    let read_resized_venues = |bytes: &[u8], capacity| {
        let index = Index::read(Cursor::new(bytes), bytes.len() as u64).unwrap();
        let stadium = index.block("stadium.dat").unwrap().offset as usize;
        assert_eq!(
            &bytes[stadium + 60..stadium + 64],
            &i32::to_le_bytes(capacity)
        );
        index.block("Stadium.tmp").unwrap()
    };
    let block = read_resized_venues(&reduced, 4_999);
    assert_eq!(block.offset, expected.len() as u64);
    let mut reduced_venues = venues.clone();
    put32(&mut reduced_venues, 24, 2);
    reduced_venues.drain(29..45);
    assert_eq!(
        &reduced[block.offset as usize..][..block.size as usize],
        reduced_venues
    );

    let restored_output = dir.0.join("recall.sav");
    let mut restored = Session::open(&reduced_output).unwrap();
    restored
        .stage_club(0, &BTreeMap::from([("capacity".into(), "5000".into())]))
        .unwrap();
    restored.export(&restored_output).unwrap();
    let added = fs::read(restored_output).unwrap();
    let block = read_resized_venues(&added, 5_000);
    reduced_venues.splice(61..61, [1_i32, 4, 0, 0].map(i32::to_le_bytes).concat());
    put32(&mut reduced_venues, 24, 3);
    assert_eq!(
        &added[block.offset as usize..][..block.size as usize],
        reduced_venues
    );
    assert_eq!(fs::read(reduced_output).unwrap(), reduced);

    let continental_dir = FixtureDir::new();
    let continental_source = continental_dir.0.join("test.sav");
    let continental_output = continental_dir.0.join("copy.sav");
    let nation = index.block("nation.dat").unwrap().offset as usize;
    let mut continental = original.clone();
    put32(&mut continental, nation + 113, 4);
    continental[table - 1] = 2;
    put32(&mut continental, table + 4, 4);
    continental[table..table + 32].rotate_left(16);
    fs::write(&continental_source, &continental).unwrap();
    let mut continental_session = Session::open(&continental_source).unwrap();
    continental_session
        .stage_club(0, &BTreeMap::from([("capacity".into(), "45000".into())]))
        .unwrap();
    continental_session.export(&continental_output).unwrap();
    let mut continental_expected = continental.clone();
    put32(&mut continental_expected, stadium + 60, 45_000);
    continental_expected[table..table + 32].rotate_right(16);
    assert_eq!(fs::read(continental_output).unwrap(), continental_expected);
    assert_eq!(fs::read(continental_source).unwrap(), continental);

    let capacity_sorted_source = dir.0.join("loan.sav");
    let capacity_sorted_output = dir.0.join("scheduled-edited.sav");
    let mut ordered = original;
    ordered[table - 1] = 3;
    ordered[table..table + 32].rotate_left(16);
    fs::write(&capacity_sorted_source, &ordered).unwrap();
    let mut ordered_session = Session::open(&capacity_sorted_source).unwrap();
    ordered_session
        .stage_club(0, &BTreeMap::from([("capacity".into(), "45000".into())]))
        .unwrap();
    ordered_session.export(&capacity_sorted_output).unwrap();
    let mut expected = ordered.clone();
    put32(&mut expected, stadium + 60, 45_000);
    expected[table..table + 32].rotate_right(16);
    assert_eq!(fs::read(capacity_sorted_output).unwrap(), expected);
    let combined_output = dir.0.join("stadium-and-honours.sav");
    ordered_session
        .stage_club(0, &BTreeMap::from([("capacity".into(), "45000".into())]))
        .unwrap();
    ordered_session
        .stage_new_club_podium(0, 0, 2001, [0, -1, -1])
        .unwrap();
    ordered_session.export(&combined_output).unwrap();
    let combined = fs::read(&combined_output).unwrap();
    let combined_index = Index::open(&combined_output).unwrap();
    let expansion = combined_index.block("club_comp_history.dat").unwrap();
    assert_eq!(
        (expansion.offset as usize, expansion.size),
        (ordered.len(), 52)
    );
    let table_end = table + 3 * 16 + 4;
    assert_eq!(
        &combined[table - 29..table_end],
        &expected[table - 29..table_end]
    );
    let reopened = Session::open(&combined_output).unwrap();
    assert_eq!(reopened.club_honours(0, 0, 10).unwrap().items.len(), 2);
    assert_eq!(fs::read(&capacity_sorted_source).unwrap(), ordered);

    let tied_output = dir.0.join("scheduled-cancelled.sav");
    ordered_session
        .stage_club(0, &BTreeMap::from([("capacity".into(), "40000".into())]))
        .unwrap();
    ordered_session.export(&tied_output).unwrap();
    let mut tied = ordered;
    put32(&mut tied, stadium + 60, 40_000);
    assert_eq!(fs::read(tied_output).unwrap(), tied);
}

#[test]
fn estimates_transfer_budget_from_balance_without_division_or_board_record() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    put32(&mut club, 87, -1);
    let mut finance = [0; 359];
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let player = [0; 70];
    let name = [0; 60];

    for (balance, expected) in [(48_707_i64, Some("48707")), (0, Some("0")), (-1, None)] {
        finance[..8].copy_from_slice(&balance.to_le_bytes());
        let original = container(&[
            ("club.dat", &club),
            ("nat_club.dat", &[]),
            ("finance.dat", &finance),
            ("general.dat", &general),
            ("staff.dat", &staff),
            ("player.dat", &player),
            ("first_names.dat", &name),
            ("second_names.dat", &[]),
            ("common_names.dat", &[]),
        ]);
        fs::write(&source, &original).unwrap();
        let mut save = Session::open(&source).unwrap();
        let profile = save.club_profile(0).unwrap();
        let estimate = profile
            .fields
            .iter()
            .find(|field| field.key == "saved_transfer_budget_estimate");
        assert_eq!(estimate.map(|field| field.value.as_str()), expected);
        assert!(estimate.is_none_or(|field| !field.editable));
        assert_eq!(fs::read(&source).unwrap(), original);
    }
}

#[test]
fn previews_combined_transfer_spending_and_club_edits_before_export() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let output = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    for offset in [83, 105, 191, 207, 475] {
        put32(&mut club, offset, -1);
    }
    let mut division = [0; 107];
    put_text(&mut division, 4, b"Liga");
    let mut finance = [0; 359];
    finance[..8].copy_from_slice(&20_000_000_i64.to_le_bytes());
    let mut board = [0; 4 + 73 + 5 * 4];
    put32(&mut board, 0, 1);
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let original = container(&[
        ("club.dat", &club),
        ("nat_club.dat", &[]),
        ("club_comp.dat", &division),
        ("Liga_0.tmp", &[]),
        ("finance.dat", &finance),
        ("man_conf.dat", &board),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("nonplayer.dat", &[]),
        ("player.dat", &[0; 70]),
        ("first_names.dat", &[0; 60]),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let budget = |save: &mut Session, key| {
        save.club_profile(0)
            .unwrap()
            .fields
            .into_iter()
            .find(|field| field.key == key)
            .map(|field| field.value)
    };
    let saved = "saved_transfer_budget_estimate";
    let prepared = "prepared_transfer_budget_estimate";
    assert_eq!(
        save.club_overview(0).unwrap().estimated_budget,
        Some(6_496_000)
    );
    assert_eq!(budget(&mut save, saved).as_deref(), Some("6496000"));
    save.stage_club(
        0,
        &BTreeMap::from([("transfer_expenses_last_season".into(), "15000000".into())]),
    )
    .unwrap();
    assert_eq!(budget(&mut save, prepared), None);
    save.stage_club(
        0,
        &BTreeMap::from([
            ("transfer_expenses".into(), "11000000".into()),
            ("transfer_income".into(), "1000000".into()),
            ("reputation".into(), "1000".into()),
        ]),
    )
    .unwrap();
    assert_eq!(budget(&mut save, saved).as_deref(), Some("6496000"));
    assert_eq!(budget(&mut save, prepared).as_deref(), Some("6295200"));
    assert_eq!(
        save.club_overview(0).unwrap().estimated_budget,
        Some(6_295_200)
    );
    save.undo_club_field(0, "reputation", None).unwrap();
    assert_eq!(budget(&mut save, prepared).as_deref(), Some("6296000"));
    save.stage_club(0, &BTreeMap::from([("reputation".into(), "1000".into())]))
        .unwrap();
    save.export(&output).unwrap();
    let mut reopened = Session::open(&output).unwrap();
    assert_eq!(budget(&mut reopened, saved).as_deref(), Some("6295200"));
    assert_eq!(budget(&mut reopened, prepared), None);
    assert_eq!(
        budget(&mut reopened, "financial_status").as_deref(),
        Some("Rico")
    );
    reopened
        .stage_club(0, &BTreeMap::from([("reputation".into(), "9000".into())]))
        .unwrap();
    assert_eq!(
        budget(&mut reopened, "financial_status").as_deref(),
        Some("Estável")
    );
    reopened.undo_club_field(0, "reputation", None).unwrap();
    assert_eq!(
        budget(&mut reopened, "financial_status").as_deref(),
        Some("Rico")
    );
    assert_eq!(fs::read(&source).unwrap(), original);
}

#[test]
fn edits_the_gate_share_independently_of_season_ticket_sales() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let output = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    let mut finance = [0; 359];
    put_text(&mut finance, 352, &0.125_f32.to_le_bytes());
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let player = [0; 70];
    let mut name = [0; 60];
    put_text(&mut name, 0, b"Jogador");
    let original = container(&[
        ("club.dat", &club),
        ("nat_club.dat", &[]),
        ("finance.dat", &finance),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &player),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let field = "season_ticket_gate_share";
    let stage = |save: &mut Session, value: &str| {
        save.stage_club(0, &BTreeMap::from([(field.into(), value.into())]))
    };
    for invalid in ["87.51", "-0.1", "NaN", "inf"] {
        assert_eq!(stage(&mut save, invalid).unwrap_err().field(), Some(field));
    }
    stage(&mut save, "87,5").unwrap();
    let changes = save.club_changes();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].before, "12,5%");
    assert_eq!(changes[0].after, "87,5%");
    save.undo_club_field(0, field, None).unwrap();
    assert!(save.club_changes().is_empty());
    stage(&mut save, "50").unwrap();
    save.export(&output).unwrap();
    let fields = Session::open(&output)
        .unwrap()
        .club_profile(0)
        .unwrap()
        .fields;
    assert!(
        fields
            .iter()
            .any(|item| item.key == field && item.value == "50")
    );
    assert!(
        fields
            .iter()
            .any(|item| item.key == "season_ticket_holders" && item.value == "0")
    );
    assert_eq!(fs::read(&source).unwrap(), original);
    let mut expected = original;
    let finance_offset = Index::open(&source)
        .unwrap()
        .block("finance.dat")
        .unwrap()
        .offset as usize;
    put_text(&mut expected, finance_offset + 352, &0.5_f32.to_le_bytes());
    assert_eq!(fs::read(&output).unwrap(), expected);
}

#[test]
fn posts_an_investment_credit_to_three_finance_fields_atomically() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let output = dir.0.join("copy.sav");
    let mut club = [0; 581];
    put_text(&mut club, 4, b"Clube A");
    let mut finance = [0; 359];
    put_text(&mut finance, 0, &(-500_i64).to_le_bytes());
    put32(&mut finance, 180, 200);
    put32(&mut finance, 340, 600);
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"3.9.68");
    let mut staff = [0; 110];
    put32(&mut staff, 8, -1);
    put32(&mut staff, 12, -1);
    let player = [0; 70];
    let mut name = [0; 60];
    put_text(&mut name, 0, b"Jogador");
    let original = container(&[
        ("club.dat", &club),
        ("nat_club.dat", &[]),
        ("finance.dat", &finance),
        ("general.dat", &general),
        ("staff.dat", &staff),
        ("player.dat", &player),
        ("first_names.dat", &name),
        ("second_names.dat", &[]),
        ("common_names.dat", &[]),
    ]);
    fs::write(&source, &original).unwrap();
    let mut save = Session::open(&source).unwrap();
    let credit = |value: &str| BTreeMap::from([("investment_credit".into(), value.into())]);
    for invalid in ["0", "-10", "2147483647"] {
        assert_eq!(
            save.stage_club(0, &credit(invalid)).unwrap_err().field(),
            Some("investment_credit")
        );
        assert!(save.club_changes().is_empty());
    }
    save.stage_club(
        0,
        &BTreeMap::from([("investment_income".into(), "700".into())]),
    )
    .unwrap();
    let quick = save
        .preview_quick_action(0, None, QuickSquadAction::Cash(1000))
        .unwrap();
    assert_eq!(quick.balance, Some((-500, 500)));
    save.stage_quick_squad(quick.id).unwrap();
    assert_eq!(save.club_changes().len(), 2);
    let repeated = save
        .preview_quick_action(0, None, QuickSquadAction::Cash(1000))
        .unwrap();
    assert_eq!(repeated.balance, Some((500, 1500)));
    save.stage_quick_squad(repeated.id).unwrap();
    save.undo_club_field(0, "balance", None).unwrap();
    assert_eq!(save.club_changes().len(), 1);
    save.stage_club(0, &BTreeMap::from([("balance".into(), "200".into())]))
        .unwrap();
    let quick = save
        .preview_quick_action(0, None, QuickSquadAction::Cash(1000))
        .unwrap();
    assert_eq!(quick.balance, Some((200, 1200)));
    save.stage_quick_squad(quick.id).unwrap();
    save.undo_club_field(0, "balance", None).unwrap();
    assert_eq!(save.club_changes().len(), 2);
    assert_eq!(
        save.preview_quick_action(0, None, QuickSquadAction::Cash(50))
            .unwrap()
            .balance,
        Some((200, 250))
    );
    save.undo_club_field(0, "balance", None).unwrap();
    assert!(
        save.preview_quick_action(0, None, QuickSquadAction::Cash(i32::MAX))
            .is_err()
    );
    let mut mixed = credit("400");
    mixed.insert("balance".into(), "25".into());
    assert!(save.stage_club(0, &mixed).is_err());
    assert_eq!(save.club_changes().len(), 1);
    save.stage_club(0, &credit("400")).unwrap();
    assert_eq!(save.club_changes().len(), 3);
    save.export(&output).unwrap();
    drop(save);
    let offset = Index::open(&source)
        .unwrap()
        .block("finance.dat")
        .unwrap()
        .offset as usize;
    let mut expected = original.clone();
    put_text(&mut expected, offset, &(-100_i64).to_le_bytes());
    put32(&mut expected, offset + 180, 600);
    put32(&mut expected, offset + 340, 1100);
    assert_eq!(fs::read(&output).unwrap(), expected);
    assert_eq!(fs::read(&source).unwrap(), original);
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
                new_suspension: None,
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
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
    {
        let linked_dir = FixtureDir::new();
        let linked_path = linked_dir.0.join("linked.sav");
        let mut linked_clubs = clubs;
        linked_clubs[580] = 1;
        linked_clubs[1161] = 1;
        let mut tactics = [255; 12 + 2 * 145];
        tactics[..8].fill(0);
        put32(&mut tactics, 8, 2);
        let mut linked_players = players.clone();
        linked_players[17] = 20;
        linked_players[23..=25].fill(20);
        let mut linked_blocks = blocks.clone();
        linked_blocks
            .retain(|(name, _)| !matches!(*name, "club.dat" | "tactics.dat" | "player.dat"));
        linked_blocks.extend([
            ("club.dat", &linked_clubs[..]),
            ("player.dat", &linked_players[..]),
            ("tactics.dat", &tactics[..]),
        ]);
        fs::write(
            linked_dir.0.join("clubs_9cf.cfg"),
            "0x14;Origem\n0x18;Destino\n",
        )
        .unwrap();
        fs::write(linked_dir.0.join("main_b_team_links.cfg"), "0x14;0x18").unwrap();
        fs::write(&linked_path, container(&linked_blocks)).unwrap();
        let mut linked = Session::open(&linked_path).unwrap();
        assert_eq!(linked.load_club_links(&linked_dir.0).unwrap(), 1);
        let contracts = |session: &Session, club| {
            session
                .squad_plan(club, "442", cm_save::PlanSection::Contracts, false, 0)
                .unwrap()
        };
        assert_eq!(contracts(&linked, 0).payroll, 1500);
        linked.stage_roster_team_move(0, 0, 3).unwrap();
        let senior = contracts(&linked, 0);
        let reserves = contracts(&linked, 1);
        assert_eq!(senior.payroll, 1500);
        assert_eq!(senior.players[0].linked_team.as_deref(), Some("Destino"));
        assert_eq!(senior.expiring, Some(1));
        assert_eq!(reserves.payroll, 1500);
        assert_eq!(reserves.missing_wages, 0);
        let borrowed = reserves.players.iter().find(|p| p.id == 0).unwrap();
        assert_eq!(borrowed.contract_kind, Some("parent"));
        assert_eq!(borrowed.wage, Some(0));
        assert!(!borrowed.expiring);
        assert_eq!(
            linked
                .recruitment_depth(Some(0), "442", false)
                .unwrap()
                .squad_size,
            0
        );
        let internal = |s: &Session| {
            s.squad_plan(0, "442", cm_save::PlanSection::Advice, false, 0)
                .unwrap()
                .needs
                .into_iter()
                .filter_map(|n| n.internal)
                .collect::<Vec<_>>()
        };
        let suggested = internal(&linked);
        assert_eq!(suggested.len(), 1);
        assert_eq!(suggested[0].id, 0);
        assert_eq!(suggested[0].linked_team.as_deref(), Some("Destino"));
        linked.stage_roster_team_move(0, 1, 1).unwrap();
        assert!(internal(&linked).is_empty());
        assert!(contracts(&linked, 0).players[0].linked_team.is_none());
        assert_eq!(contracts(&linked, 1).total, 1);
        assert!(!linked.has_pending_changes());
    }
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut save = Session::open(&source).unwrap();
    let mut terms = save.contract_terms(save.player(0).unwrap()).unwrap().0;
    terms.wage = 1_600;
    let request = TransferRequest {
        kind: Default::default(),
        club_id: 1,
        date: "2001-07-16",
        fee: 90_000,
        exchange: None,
        conditions: Some(TransferConditions {
            installments: 12,
            sell_on_percent: 25,
            league_bonus: 5_000,
            league_games: 30,
            international_bonus: 7_000,
            international_games: 10,
        }),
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
        new_suspension: None,
        contract,
        trial_end: None,
        loan_end: None,
        loan_recall: false,
        loan_options: Default::default(),
        new_loan: None,
        release_compensation,
        transfer,
    };
    let abilities = save.player(0).unwrap().abilities;
    assert!(save.can_schedule_transfer(save.player(0).unwrap()));
    save.stage_player_profile(
        0,
        profile(abilities, Some(terms.clone()), None, None, ["João", "", ""]),
    )
    .unwrap();
    let renewal = save
        .preview_quick_action(
            0,
            None,
            cm_save::QuickSquadAction::RenewContracts { years: 3 },
        )
        .unwrap();
    assert_eq!(renewal.rows.len(), 1);
    let row = renewal.rows[0].renewal.as_ref().unwrap();
    assert_eq!(
        (
            row.before.as_str(),
            row.after.as_str(),
            row.wage,
            row.suggested
        ),
        ("2001-10-31", "2004-10-31", 1_600, true)
    );
    assert!(save.stage_quick_squad(renewal.id).is_err());
    assert!(save.stage_quick_selection(renewal.id, Some(&[1])).is_err());
    save.stage_quick_selection(renewal.id, Some(&[0])).unwrap();
    let renewed = save
        .contract_terms(save.player(0).unwrap())
        .unwrap()
        .1
        .unwrap();
    assert_eq!(renewed.ends_on.as_deref(), Some("2004-10-31"));
    assert_eq!(renewed.wage, 1_600);
    assert!(
        save.contract_terms(save.player(1).unwrap())
            .unwrap()
            .1
            .is_none()
    );
    save.undo_quick_squad(renewal.id).unwrap();
    assert_eq!(
        save.contract_terms(save.player(0).unwrap()).unwrap().1,
        Some(terms.clone())
    );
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
    assert_eq!(Some(deal.conditions), request.conditions);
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
    let offer = index.block("transfer.dat").unwrap().offset as usize + 8;
    assert_eq!(
        &actual[offer + 53..offer + 65],
        &[136, 19, 0, 0, 30, 88, 27, 0, 0, 10, 25, 12]
    );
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

    let mut existing = Session::open(&copy).unwrap();
    let player = existing.player(0).unwrap();
    let abilities = player.abilities;
    assert!(existing.can_edit_scheduled_transfer(player));
    assert!(existing.can_cancel_scheduled_transfer(player));
    let unchanged_profile = || profile(abilities, None, None, None, ["João", "", ""]);
    let revised = TransferRequest {
        date: "2001-07-18",
        fee: 95_000,
        wage: 2_500,
        contract_end: "2004-06-30",
        conditions: Some(TransferConditions {
            installments: 0,
            international_bonus: 0,
            sell_on_percent: 40,
            league_games: 20,
            ..request.conditions.unwrap()
        }),
        ..request
    };
    assert!(
        existing
            .stage_player_profile_with_transfer(
                0,
                unchanged_profile(),
                ScheduledTransferRequest::Update(TransferRequest {
                    contract_end: "2001-07-17",
                    ..revised
                }),
            )
            .is_err()
    );
    assert_eq!(existing.changed_players().count(), 0);
    let invalid = existing.stage_player_profile_with_transfer(
        0,
        unchanged_profile(),
        ScheduledTransferRequest::Update(TransferRequest {
            conditions: Some(TransferConditions {
                sell_on_percent: 101,
                ..revised.conditions.unwrap()
            }),
            ..revised
        }),
    );
    assert!(invalid.is_err());
    assert_eq!(existing.changed_players().count(), 0);
    existing
        .stage_player_profile_with_transfer(
            0,
            unchanged_profile(),
            ScheduledTransferRequest::Update(TransferRequest { ..revised }),
        )
        .unwrap();
    let edited = dir.0.join("scheduled-edited.sav");
    existing.export(&edited).unwrap();
    let mut modified = Session::open(&edited).unwrap();
    let player = modified.player(0).unwrap();
    let deal = modified.future_transfer(player).unwrap();
    assert_eq!(deal.date, revised.date);
    assert_eq!(deal.fee, revised.fee);
    assert_eq!(Some(deal.conditions), revised.conditions);
    assert_eq!(deal.wage, Some(revised.wage));
    assert_eq!(deal.contract_end.as_deref(), Some(revised.contract_end));
    assert_eq!(modified.contract_terms(player).unwrap().0.wage, 1_600);
    modified
        .stage_player_profile_with_transfer(
            0,
            unchanged_profile(),
            ScheduledTransferRequest::Cancel,
        )
        .unwrap();
    modified.undo_field(0, "scheduled_transfer").unwrap();
    assert_eq!(modified.changed_players().count(), 0);
    modified
        .stage_player_profile_with_transfer(
            0,
            unchanged_profile(),
            ScheduledTransferRequest::Cancel,
        )
        .unwrap();
    let cancelled = dir.0.join("scheduled-cancelled.sav");
    modified.export(&cancelled).unwrap();
    let removed = Session::open(&cancelled).unwrap();
    let player = removed.player(0).unwrap();
    assert!(removed.future_transfer(player).is_none());
    assert!(removed.can_schedule_transfer(player));
    assert_eq!(removed.contract_terms(player).unwrap().0.wage, 1_600);
    assert_eq!(
        removed.release_status(removed.player(1).unwrap()),
        Some((true, None))
    );
    assert_eq!(fs::read(&copy).unwrap(), actual);
    let mut swap = Session::open(&source).unwrap();
    assert_eq!(
        swap.transfer_exchange_players(0, 1, "", 0, 50).items[0].id,
        1
    );
    let exchange = TransferExchangeRequest {
        player_id: 1,
        wage: 1_750,
        contract_end: "2004-06-30",
    };
    let swap_profile = |exchange| {
        profile(
            abilities,
            None,
            Some(TransferRequest {
                exchange: Some(exchange),
                ..request
            }),
            None,
            ["João", "", ""],
        )
    };
    assert!(
        swap.stage_player_profile(
            0,
            swap_profile(TransferExchangeRequest {
                player_id: 0,
                ..exchange
            })
        )
        .is_err()
    );
    assert_eq!(swap.changed_players().count(), 0);
    swap.stage_player_profile(0, swap_profile(exchange))
        .unwrap();
    let donor = swap.player(1).unwrap();
    assert!(!swap.can_schedule_transfer(donor));
    assert_eq!(swap.release_status(donor), None);
    let swap_copy = dir.0.join("exchange.sav");
    swap.export(&swap_copy).unwrap();
    let mut swap = Session::open(&swap_copy).unwrap();
    let swap_deal = swap.future_transfer(swap.player(0).unwrap()).unwrap();
    let [participant] = swap_deal.exchanges.as_slice() else {
        panic!("expected one exchange player");
    };
    assert_eq!(participant.player_id, 1);
    assert_eq!(participant.wage, Some(exchange.wage));
    assert_eq!(
        participant.contract_end.as_deref(),
        Some(exchange.contract_end)
    );
    assert_eq!(swap.player(0).unwrap().club_id, Some(0));
    assert_eq!(swap.player(1).unwrap().club_id, Some(1));
    assert_eq!(swap.release_status(swap.player(1).unwrap()), None);
    assert!(swap.can_edit_scheduled_transfer(swap.player(0).unwrap()));
    assert!(swap.can_cancel_scheduled_transfer(swap.player(0).unwrap()));
    let scheduled_swap = |wage, contract_end| {
        ScheduledTransferRequest::Update(TransferRequest {
            date: "2001-07-18",
            fee: 110_000,
            wage: 2_100,
            exchange: Some(TransferExchangeRequest {
                wage,
                contract_end,
                ..exchange
            }),
            ..request
        })
    };
    assert!(
        swap.stage_player_profile_with_transfer(
            0,
            unchanged_profile(),
            scheduled_swap(2_250, "2001-07-18")
        )
        .is_err()
    );
    assert_eq!(swap.changed_players().count(), 0);
    swap.stage_player_profile_with_transfer(
        0,
        unchanged_profile(),
        scheduled_swap(2_250, "2005-06-30"),
    )
    .unwrap();
    let swap_edited = dir.0.join("exchange-edited.sav");
    swap.export(&swap_edited).unwrap();
    let reopened_swap = Session::open(&swap_edited).unwrap();
    let edited_deal = reopened_swap
        .future_transfer(reopened_swap.player(0).unwrap())
        .unwrap();
    assert_eq!(
        (edited_deal.date.as_str(), edited_deal.fee, edited_deal.wage),
        ("2001-07-18", 110_000, Some(2_100))
    );
    assert_eq!(
        (
            edited_deal.exchanges[0].player_id,
            edited_deal.exchanges[0].wage,
            edited_deal.exchanges[0].contract_end.as_deref()
        ),
        (1, Some(2_250), Some("2005-06-30"))
    );
    swap.stage_player_profile_with_transfer(
        0,
        unchanged_profile(),
        ScheduledTransferRequest::Cancel,
    )
    .unwrap();
    assert!(matches!(
        swap.pending_scheduled_transfer(swap.player(0).unwrap()),
        Some(None)
    ));
    swap.undo_field(0, "scheduled_transfer").unwrap();
    assert_eq!(swap.changed_players().count(), 0);
    swap.stage_player_profile_with_transfer(
        0,
        unchanged_profile(),
        ScheduledTransferRequest::Cancel,
    )
    .unwrap();
    let swap_cancelled = dir.0.join("exchange-cancelled.sav");
    swap.export(&swap_cancelled).unwrap();
    let reopened_swap = Session::open(&swap_cancelled).unwrap();
    assert!(
        reopened_swap
            .future_transfer(reopened_swap.player(0).unwrap())
            .is_none()
    );
    for (id, club) in [(0, 0), (1, 1)] {
        let player = reopened_swap.player(id).unwrap();
        assert!(reopened_swap.can_schedule_transfer(player));
        assert_eq!(player.club_id, Some(club));
        assert_eq!(reopened_swap.contract_terms(player).unwrap().0.wage, 1_500);
    }
    let source_index = Index::open(&source).unwrap();
    let mut signing_bytes = bytes.clone();
    let offset = |name| source_index.block(name).unwrap().offset as usize;
    put32(&mut signing_bytes, offset("staff.dat") + 110 + 57, -1);
    put32(&mut signing_bytes, offset("club.dat") + 581 + 215, -1);
    put32(&mut signing_bytes, offset("contract.dat") + 8 + 80, -1);
    put32(&mut signing_bytes, offset("general.dat") + 4007 + 79, -1);
    let signing_source = dir.0.join("signings-source.sav");
    fs::write(&signing_source, &signing_bytes).unwrap();
    let mut signings = Session::open(&signing_source).unwrap();
    let prepare_signing = |save: &mut Session, id, kind, fee| {
        let player = save.player(id).unwrap();
        let names = if id == 0 {
            ["João", "", ""]
        } else {
            ["", "", ""]
        };
        save.stage_player_profile(
            id,
            profile(
                player.abilities,
                None,
                Some(TransferRequest {
                    kind,
                    fee,
                    conditions: None,
                    date: "",
                    ..request
                }),
                None,
                names,
            ),
        )
    };
    assert!(prepare_signing(&mut signings, 0, TransferKind::FreeAgent, 0).is_err());
    assert!(prepare_signing(&mut signings, 1, TransferKind::PreContract, 0).is_err());
    assert!(prepare_signing(&mut signings, 0, TransferKind::PreContract, 1).is_err());
    assert!(signings.changed_players().next().is_none());
    prepare_signing(&mut signings, 0, TransferKind::PreContract, 0).unwrap();
    prepare_signing(&mut signings, 1, TransferKind::FreeAgent, 0).unwrap();
    let signings_copy = dir.0.join("signings.sav");
    signings.export(&signings_copy).unwrap();
    let signings = Session::open(&signings_copy).unwrap();
    for (id, club, kind, date) in [
        (0, Some(0), TransferKind::PreContract, "2001-11-01"),
        (1, None, TransferKind::FreeAgent, "2001-07-15"),
    ] {
        let player = signings.player(id).unwrap();
        assert_eq!(player.club_id, club);
        let deal = signings.future_transfer(player).unwrap();
        assert_eq!(
            (deal.kind, deal.date.as_str(), deal.fee, deal.wage),
            (kind, date, 0, Some(2_000))
        );
        assert!(signings.can_cancel_scheduled_transfer(player));
    }
    // The synthetic save contains two dated offers: July 15 and November 1, 2001.
    let mut unordered_bytes = fs::read(&signings_copy).unwrap();
    let transfer = Index::open(&signings_copy)
        .unwrap()
        .block("transfer.dat")
        .unwrap();
    let start = transfer.offset as usize;
    let july = [195, 0, 209, 7, 0, 0, 0, 0];
    let november = [48, 1, 209, 7, 0, 0, 0, 0];
    let queue = start
        + unordered_bytes[start..start + transfer.size as usize]
            .windows(28)
            .position(|rows| {
                rows[..4] == 2_u32.to_le_bytes() && rows[4..12] == july && rows[16..24] == november
            })
            .unwrap()
        + 4;
    unordered_bytes[queue..queue + 24].rotate_left(12);
    let unordered_source = dir.0.join("unordered-signings.sav");
    fs::write(&unordered_source, &unordered_bytes).unwrap();
    let mut unordered = Session::open(&unordered_source).unwrap();
    let abilities = unordered.player(0).unwrap().abilities;
    unordered
        .stage_player_profile_with_transfer(
            0,
            profile(abilities, None, None, None, ["João", "", ""]),
            ScheduledTransferRequest::Cancel,
        )
        .unwrap();
    let reordered_copy = dir.0.join("reordered-signings.sav");
    unordered.export(&reordered_copy).unwrap();
    let reopened = Session::open(&reordered_copy).unwrap();
    assert!(
        reopened
            .future_transfer(reopened.player(0).unwrap())
            .is_none()
    );
    let retained = reopened
        .future_transfer(reopened.player(1).unwrap())
        .unwrap();
    assert_eq!(retained.date, "2001-07-15");
    assert_eq!(fs::read(&unordered_source).unwrap(), unordered_bytes);
    assert_eq!(fs::read(&signing_source).unwrap(), signing_bytes);
    assert_eq!(fs::read(&source).unwrap(), bytes);
    for result in [edited, cancelled] {
        let result_bytes = fs::read(&result).unwrap();
        let result_index = Index::open(&result).unwrap();
        for (name, before) in index
            .blocks()
            .filter(|(name, _)| !matches!(*name, "contract.dat" | "transfer.dat"))
        {
            let after = result_index.block(name).unwrap();
            assert_eq!(
                &actual[before.offset as usize..(before.offset + before.size) as usize],
                &result_bytes[after.offset as usize..(after.offset + after.size) as usize],
                "{name}"
            );
        }
    }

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
fn planning_tracks_renewal_and_clause_undo_independently() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let start = block.offset as usize;
            (name, &base[start..start + block.size as usize])
        })
        .collect();
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut contracts = [0; 88];
    put32(&mut contracts, 4, 1);
    let record = &mut contracts[8..];
    put32(record, 4, 88);
    put32(record, 12, 1_500);
    record[28] = 2;
    put32(record, 33, 300_000);
    put32(record, 37, (2001 << 16) | 181);
    put32(record, 45, (2001 << 16) | 240);
    record[53] = 2;
    put32(record, 74, -1);
    blocks.extend([
        ("general.dat", &general[..]),
        ("contract.dat", &contracts[..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    let report = |s: &Session| {
        s.squad_plan(88, "442", cm_save::PlanSection::Contracts, false, 0)
            .unwrap()
    };
    let before = report(&session);
    assert_eq!(before.expiring, Some(1));
    assert_eq!(before.players[0].clause_flags, [2, 0, 0, 0]);
    let player = session.player(121).unwrap();
    let mut terms = session.contract_terms(player).unwrap().0;
    terms.ends_on = Some("2004-06-30".into());
    terms.clauses[3] = true;
    session
        .stage_player_profile(
            121,
            ProfileEdit {
                abilities: player.abilities,
                names: ["João", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: None,
                suspensions: None,
                new_suspension: None,
                contract: Some(terms),
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
        .unwrap();
    let renewed = report(&session);
    assert_eq!(renewed.expiring, Some(0));
    let row = renewed.players.iter().find(|p| p.id == 121).unwrap();
    assert_eq!(row.clause_flags, [2, 0, 0, 1]);
    assert_eq!(row.expiry.as_deref(), Some("2004-06-30"));
    session.undo_field(121, "contract:end").unwrap();
    let restored = report(&session);
    assert_eq!(restored.expiring, Some(1));
    assert_eq!(restored.players[0].clause_flags, [2, 0, 0, 1]);
    session.undo_field(121, "contract:clause3").unwrap();
    assert_eq!(report(&session).players[0].clause_flags, [2, 0, 0, 0]);
    assert_eq!(session.changed_players().count(), 0);
    assert_eq!(fs::read(source).unwrap(), bytes);
}

#[test]
fn uses_indexed_parent_and_loan_contracts_even_when_a_club_has_another_record() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    base[index.block("player.dat").unwrap().offset as usize + 15] = 20;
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
    let internal = |s: &Session| {
        s.squad_plan(99, "442", cm_save::PlanSection::Advice, false, 0)
            .unwrap()
            .needs
            .into_iter()
            .find(|n| n.position == "goalkeeper")
            .unwrap()
            .internal
    };
    assert!(internal(&session).is_none());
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
                new_suspension: None,
                contract: Some(contract.clone()),
                trial_end: None,
                loan_end: end,
                loan_recall: recall,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    stage(&mut session, Some("2001-07-16"), false).unwrap();
    let payroll = |club| {
        session
            .squad_plan(club, "442", cm_save::PlanSection::Contracts, false, 0)
            .unwrap()
    };
    assert_eq!(
        internal(&session).unwrap().loan_end.as_deref(),
        Some("2001-07-16")
    );
    let borrower = payroll(88);
    let parent = payroll(99);
    assert_eq!(borrower.payroll, 1500);
    assert_eq!(parent.payroll, 800);
    assert!(parent.players[0].lent_out);
    assert_eq!(parent.players[0].loan_end.as_deref(), Some("2001-07-16"));
    assert_eq!(parent.players[0].release_fee, Some(500_000));
    assert_eq!(parent.players[0].clause_flags, [1, 0, 0, 0]);
    assert_eq!(parent.players[0].contract_kind, Some("fixed"));
    assert_eq!(borrower.players[0].contract_kind, Some("borrowed"));
    assert_eq!(borrower.players[0].clause_flags, [0; 4]);
    assert_eq!(borrower.players[0].release_fee, None);
    assert_eq!(borrower.missing_expiries, 0);
    assert_eq!(parent.expiring, Some(1));
    assert_eq!(borrower.expiring, Some(0));
    assert!(parent.players[0].expiring);
    assert!(!borrower.players[0].expiring);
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

    let options = LoanOptions {
        wage_share: Some(800),
        allow_cup_matches: Some(false),
        allow_parent_matches: Some(true),
    };
    let stage_options = |session: &mut Session, loan_options, primary_wage| {
        let mut terms = session
            .contract_terms(session.player(121).unwrap())
            .unwrap()
            .0;
        terms.wage = primary_wage;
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
                new_suspension: None,
                contract: Some(terms),
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options,
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    assert!(stage_options(&mut reopened, options, 2_300).is_err());
    drop(reopened);
    let mut session = Session::open(&source).unwrap();
    let error = stage_options(&mut session, options, 799).unwrap_err();
    assert_eq!(error.field(), Some("loan-wage"));
    assert!(session.changed_players().next().is_none());
    stage_options(&mut session, options, 1_500).unwrap();
    let pending = session.loan_contract(session.player(121).unwrap()).unwrap();
    assert_eq!(pending.pending_end, None);
    assert_eq!(pending.pending_options, options);
    let split = |save: &Session| {
        [88, 99].map(|club| {
            save.squad_plan(club, "442", cm_save::PlanSection::Contracts, false, 0)
                .unwrap()
                .payroll
        })
    };
    assert_eq!(split(&session), [800, 700]);
    let edited = dir.0.join("loan.sav");
    session.export(&edited).unwrap();
    let unchanged = fs::read(&source).unwrap();
    let mut expected_terms = unchanged.clone();
    let temporary = start + 80;
    put32(&mut expected_terms, temporary + 12, 800);
    put32(&mut expected_terms, temporary + 54, 800);
    expected_terms[temporary + 28] = 0;
    expected_terms[temporary + 29] = 1;
    assert_eq!(fs::read(&edited).unwrap(), expected_terms);
    let reopened = Session::open(&edited).unwrap();
    let saved = reopened
        .loan_contract(reopened.player(121).unwrap())
        .unwrap();
    assert_eq!(split(&reopened), [800, 700]);
    assert_eq!(saved.wage_share, Some(800));
    assert!(!saved.allow_cup_matches);
    assert!(saved.allow_parent_matches);
    assert_eq!(saved.ends_on, "2001-10-31");
    drop(reopened);

    stage_options(&mut session, options, 1_500).unwrap();
    session.undo_field(121, "loan:cup").unwrap();
    session.undo_field(121, "loan:wage").unwrap();
    assert_eq!(split(&session), [1500, 0]);
    let pending = session.loan_contract(session.player(121).unwrap()).unwrap();
    assert_eq!(pending.pending_options.allow_parent_matches, Some(true));
    assert_eq!(pending.pending_options.allow_cup_matches, None);
    assert_eq!(pending.pending_options.wage_share, None);
    session.undo_field(121, "loan:parent").unwrap();
    assert!(session.changed_players().next().is_none());
    assert_eq!(fs::read(&source).unwrap(), unchanged);
}

#[test]
fn edits_suspension_terms_without_changing_matches_served_or_other_players() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let lifecycle = dir.0.join("recall.sav");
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
    let mut fitness = [0; 31 * 3 + 14];
    for row in fitness[..31 * 3].as_chunks_mut::<31>().0 {
        put32(row, 0, 2001 << 16);
        put32(row, 14, -1);
    }
    blocks.push(("injury.dat", &fitness));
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
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 15);
    blocks.push(("general.dat", &general));
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    let player = session.player(121).unwrap();
    let available = |session: &Session| session.recruitment_depth(Some(88), "442", true).unwrap();
    assert!(available(&session).issues[0].suspended);
    assert_eq!(available(&session).squad_size, 0);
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
    let stage = |session: &mut Session, changes: &[(u16, u16)], new_suspension| {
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
                new_suspension,
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    stage(&mut session, &[(0, 5), (1, 6)], None).unwrap();
    let batch = session
        .preview_quick_action(88, None, QuickSquadAction::ClearSuspensions)
        .unwrap();
    assert!(
        batch
            .rows
            .iter()
            .any(|row| row.before == 5 && row.after == 0)
    );
    session.stage_quick_squad(batch.id).unwrap();
    assert_eq!(available(&session).squad_size, 1);
    assert_eq!(
        session
            .suspensions(session.player(121).unwrap())
            .next()
            .unwrap()
            .value,
        0
    );
    session.undo_quick_squad(batch.id).unwrap();
    assert_eq!(available(&session).squad_size, 0);
    assert_eq!(
        session
            .suspensions(session.player(121).unwrap())
            .next()
            .unwrap()
            .value,
        5
    );
    assert!(stage(&mut session, &[(0, 1)], None).is_err());
    assert!(stage(&mut session, &[(2, 4)], None).is_err());
    assert!(stage(&mut session, &[(0, 4), (0, 5)], None).is_err());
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
    let mut expected = bytes.clone();
    expected[start] = 5;
    put_text(&mut expected, start + 22, &6_i16.to_le_bytes());
    assert_eq!(fs::read(&copy).unwrap(), expected);

    let mut session = Session::open(&source).unwrap();
    let player = session.player(322).unwrap();
    assert_eq!(session.suspension_authorities(player), [0]);
    let add = |session: &mut Session, total| {
        session.stage_player_profile(
            322,
            ProfileEdit {
                abilities: Abilities { ca: 0, pa: -6 },
                names: ["", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: None,
                suspensions: None,
                new_suspension: Some(NewSuspension {
                    authority: 0,
                    by_matches: true,
                    total,
                }),
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    assert!(add(&mut session, 128).is_err());
    add(&mut session, 2).unwrap();
    session.undo_field(322, "new_suspension").unwrap();
    assert_eq!(session.changed_players().count(), 0);
    add(&mut session, 2).unwrap();
    stage(&mut session, &[(0, 0), (1, 6)], None).unwrap();
    session.undo_field(121, "suspension:0").unwrap();
    assert_eq!(
        session
            .suspensions(session.player(121).unwrap())
            .next()
            .unwrap()
            .value,
        3
    );
    stage(&mut session, &[(0, 0), (1, 6)], None).unwrap();
    session.export(&lifecycle).unwrap();
    let reloaded = Session::open(&lifecycle).unwrap();
    let remaining: Vec<_> = reloaded
        .suspensions(reloaded.player(121).unwrap())
        .collect();
    assert_eq!(remaining.len(), 1);
    assert_eq!((remaining[0].id, remaining[0].value), (1, 6));
    let other: Vec<_> = reloaded
        .suspensions(reloaded.player(322).unwrap())
        .collect();
    assert_eq!(other.len(), 2);
    assert_eq!((other[0].id, other[0].value), (2, 2));
    assert_eq!((other[1].id, other[1].value), (3, 2));
    assert_eq!(other[1].authorities, [0]);
    assert_eq!(other[1].starts_on, "2001-01-16");
    assert_eq!(fs::read(&source).unwrap(), bytes);
}

#[test]
fn quick_squad_checks_the_preview_and_preserves_other_fields_during_undo_and_export() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    let player = index.block("player.dat").unwrap().offset as usize;
    let mut players = [0; 3 * 70];
    players[..140].copy_from_slice(&base[player..player + 140]);
    put32(&mut players, 140, 910);
    players[20] = 15;
    players[23] = 17;
    players[24] = 15;
    players[140 + 20] = 20;
    players[140 + 23] = 15;
    players[140 + 24] = 14;
    let mut fitness = [0; 31 * 3 + 4 + 48 + 10];
    put32(&mut fitness, 31 * 3, 1);
    fitness[31 * 3 + 4] = u8::MAX;
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 15);
    let mut preferences = [u8::MAX; 52 * 2];
    put32(&mut preferences, 0, 0);
    put32(&mut preferences, 52, 1);
    for (slot, id) in [89, 90, 91].into_iter().enumerate() {
        put32(&mut preferences, 16 + 4 * slot, id);
    }
    let mut clubs = [0; 581 * 4];
    let clubs_start = index.block("club.dat").unwrap().offset as usize;
    clubs[..581].copy_from_slice(&base[clubs_start..clubs_start + 581]);
    for (row, id) in clubs[581..].chunks_exact_mut(581).zip(89..=91) {
        put32(row, 0, id);
        put_text(row, 4, format!("Club {id}").as_bytes());
    }
    for (i, (team, condition, morale)) in [(1, 9_000_i16, 8), (1, 9_800, 12), (2, 7_500, 9)]
        .into_iter()
        .enumerate()
    {
        let row = staff + 110 * i;
        put32(&mut base, row, i as i32);
        put32(&mut base, row + 57, 88);
        base[row + 94] = team;
        put32(&mut base, row + 101, if i < 2 { i as i32 } else { -1 });
        players[70 * i + 69] = morale;
        put32(&mut fitness, 31 * i, 2001 << 16);
        put_text(&mut fitness, 31 * i + 8, &condition.to_le_bytes());
        put_text(&mut fitness, 31 * i + 10, &6_200_i16.to_le_bytes());
        put32(&mut fitness, 31 * i + 14, -1);
    }
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let start = block.offset as usize;
            (
                name,
                match name {
                    "player.dat" => &players[..],
                    "club.dat" => &clubs[..],
                    _ => &base[start..start + block.size as usize],
                },
            )
        })
        .collect();
    blocks.push(("injury.dat", &fitness));
    blocks.push(("general.dat", &general));
    blocks.push(("Preferences.dat", &preferences));
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();

    let mut save = Session::open(&source).unwrap();
    let rival = save
        .preview_quick_action(
            88,
            None,
            QuickSquadAction::DestroyRival {
                balance: -100_000_000,
            },
        )
        .unwrap();
    assert_eq!(rival.injury_slots, 1);
    assert_eq!(rival.rows.len(), 6);
    assert!(rival.rows.iter().all(|row| row.player_id != 910));
    let injuries: Vec<_> = rival
        .rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| (row.field == QuickSquadField::Injury).then_some(index))
        .collect();
    assert!(
        save.stage_destroy_rival(rival.id, &injuries, false, &BTreeMap::new())
            .is_err()
    );
    assert_eq!(save.changed_players().count(), 0);
    let selected: Vec<_> = rival
        .rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| {
            (row.player_id == 121 && row.field != QuickSquadField::Morale).then_some(index)
        })
        .collect();
    assert!(
        save.stage_destroy_rival(rival.id, &selected, false, &BTreeMap::new())
            .is_err()
    );
    assert_eq!(save.changed_players().count(), 0);
    let injury = *selected
        .iter()
        .find(|index| rival.rows[**index].field == QuickSquadField::Injury)
        .unwrap();
    save.stage_destroy_rival(rival.id, &selected, false, &BTreeMap::from([(injury, 1)]))
        .unwrap();
    assert_eq!(save.changed_players().count(), 1);
    let pending = save.pending_squad_state(save.player(121).unwrap()).unwrap();
    assert_eq!((pending.fitness, pending.morale), (Some(1_000), 8));
    assert_eq!(pending.injury.unwrap().full_days, 181);
    let preferences = save.preferences(save.player(121).unwrap()).unwrap();
    assert_eq!(
        preferences.pending.unwrap()[1]
            .each_ref()
            .map(|slot| slot.as_ref().unwrap().id),
        [89, 88, 91]
    );
    save.undo_quick_squad(rival.id).unwrap();
    assert_eq!(save.changed_players().count(), 0);
    assert!(
        save.preferences(save.player(121).unwrap())
            .unwrap()
            .pending
            .is_none()
    );
    let winger = cm_save::QuickAttributePreset::Winger;
    use cm_save::QuickSuggestionSide::{Both, Left, Right};
    for side in [Both, Right, Left] {
        assert_eq!(
            save.quick_attribute_preset_fit(save.player(121).unwrap(), winger, side),
            Some(cm_save::QuickPresetFit {
                position: ("attacking_midfielder", 15),
                sides: vec![("right_side", 17), ("left_side", 15)],
            })
        );
    }
    for side in [Both, Right] {
        assert_eq!(
            save.quick_attribute_preset_fit(save.player(910).unwrap(), winger, side),
            Some(cm_save::QuickPresetFit {
                position: ("attacking_midfielder", 20),
                sides: vec![("right_side", 15)],
            })
        );
    }
    assert_eq!(
        save.quick_attribute_preset_fit(save.player(910).unwrap(), winger, Left),
        None
    );
    let preview = save
        .preview_quick_squad(88, Some(1), QuickSquadField::Fitness, 9_500)
        .unwrap();
    assert_eq!(preview.unchanged, 1);
    assert_eq!(preview.rows.len(), 1);
    assert_eq!(
        (preview.rows[0].player_id, preview.rows[0].before),
        (121, 9_000)
    );
    assert_eq!(save.changed_players().count(), 0);
    let stale = preview.id;
    let morale = save
        .preview_quick_squad(88, None, QuickSquadField::Morale, 18)
        .unwrap();
    assert_eq!(morale.rows.len(), 3);
    assert!(save.stage_quick_squad(stale).is_err());
    assert_eq!(save.changed_players().count(), 0);
    save.stage_quick_squad(morale.id).unwrap();
    let preview = save
        .preview_quick_squad(88, Some(1), QuickSquadField::Fitness, 9_500)
        .unwrap();
    save.stage_quick_squad(preview.id).unwrap();
    let player = save.player(121).unwrap();
    let state = save.pending_squad_state(player).unwrap();
    assert_eq!(
        (state.fitness, state.morale, state.match_fitness),
        (Some(9_500), 18, Some(6_200))
    );
    save.undo_quick_squad(morale.id).unwrap();
    assert_eq!(
        save.pending_squad_state(save.player(121).unwrap())
            .unwrap()
            .morale,
        8
    );
    assert!(save.export(&source).is_err());
    assert_eq!(save.quick_squad_batches(121).count(), 1);
    let recovery = save
        .preview_quick_action(
            88,
            Some(2),
            QuickSquadAction::Recover {
                match_fitness: true,
            },
        )
        .unwrap();
    assert_eq!(recovery.rows.len(), 3);
    assert!(recovery.rows.iter().all(|row| row.player_id == 910));
    save.stage_quick_squad(recovery.id).unwrap();
    let reserve = save.player(910).unwrap();
    let state = save.pending_squad_state(reserve).unwrap();
    assert_eq!(
        (state.fitness, state.morale, state.match_fitness),
        (Some(10_000), 20, Some(10_000))
    );

    let abilities = save
        .preview_quick_action(
            88,
            None,
            QuickSquadAction::Abilities {
                ca: Some(200),
                pa: Some(200),
            },
        )
        .unwrap();
    assert!(save.stage_quick_selection(abilities.id, Some(&[])).is_err());
    assert!(
        save.stage_quick_selection(abilities.id, Some(&[999]))
            .is_err()
    );
    save.stage_quick_selection(abilities.id, Some(&[910]))
        .unwrap();
    assert!(save.pending(save.player(121).unwrap()).is_none());
    assert_eq!(
        save.pending(save.player(910).unwrap()),
        Some(Abilities { ca: 200, pa: 200 })
    );
    save.stage(910, Abilities { ca: 190, pa: 200 }).unwrap();
    save.undo_quick_squad(abilities.id).unwrap();
    assert_eq!(
        save.pending(save.player(910).unwrap()),
        Some(Abilities { ca: 190, pa: 0 })
    );
    save.undo_field(910, "ability:ca").unwrap();

    let attributes = save
        .preview_quick_action(
            88,
            None,
            QuickSquadAction::Attributes {
                technical: true,
                mental: false,
                physical: true,
                goalkeeping: false,
            },
        )
        .unwrap();
    assert!(attributes.rows.iter().all(|row| row.after > row.before));
    save.stage_quick_selection(attributes.id, Some(&[121]))
        .unwrap();
    assert!(
        save.attributes(save.player(121).unwrap())
            .any(|field| field.key == "pace" && field.value == 20 && field.edited)
    );
    assert!(
        save.attributes(save.player(910).unwrap())
            .all(|field| !field.edited)
    );
    save.undo_quick_squad(attributes.id).unwrap();
    for (preset, keys) in [
        (
            cm_save::QuickAttributePreset::Sweeper,
            &["positioning", "marking", "jumping"][..],
        ),
        (
            cm_save::QuickAttributePreset::WideMidfielder,
            &["movement", "technique", "dribbling", "teamwork"][..],
        ),
        (
            cm_save::QuickAttributePreset::WingBack,
            &["positioning", "technique", "dribbling", "teamwork"][..],
        ),
        (
            cm_save::QuickAttributePreset::SecondStriker,
            &[
                "movement",
                "technique",
                "jumping",
                "dribbling",
                "positioning",
                "passing",
            ][..],
        ),
        (
            cm_save::QuickAttributePreset::CentralMidfielder,
            &["movement", "technique", "dribbling", "positioning"][..],
        ),
        (
            cm_save::QuickAttributePreset::Winger,
            &["dribbling", "technique", "positioning", "passing"][..],
        ),
        (
            cm_save::QuickAttributePreset::AttackingMidfielder,
            &["technique", "work_rate", "positioning", "dribbling"][..],
        ),
        (
            cm_save::QuickAttributePreset::Goalkeeper,
            &[
                "handling",
                "aggression",
                "agility",
                "jumping",
                "positioning",
            ][..],
        ),
        (
            cm_save::QuickAttributePreset::CentreBack,
            &["positioning", "marking"][..],
        ),
        (
            cm_save::QuickAttributePreset::DefensiveMidfielder,
            &[
                "positioning",
                "agility",
                "determination",
                "movement",
                "dribbling",
                "passing",
            ][..],
        ),
        (
            cm_save::QuickAttributePreset::FullBack,
            &[
                "dribbling",
                "positioning",
                "technique",
                "teamwork",
                "stamina",
                "passing",
            ][..],
        ),
        (
            cm_save::QuickAttributePreset::Striker,
            &[
                "jumping",
                "movement",
                "determination",
                "heading",
                "passing",
                "technique",
                "work_rate",
            ][..],
        ),
    ] {
        let preview = save
            .preview_quick_action(88, None, QuickSquadAction::AttributePreset(preset))
            .unwrap();
        assert!(keys.iter().all(|key| {
            preview
                .rows
                .iter()
                .any(|row| row.field.attribute_key() == Some(*key))
        }));
        assert!(preview.rows.iter().all(|row| {
            keys.contains(&row.field.attribute_key().unwrap()) && row.after > row.before
        }));
        assert!(
            save.attributes(save.player(121).unwrap())
                .all(|field| !field.edited)
        );
        save.stage_quick_selection(preview.id, Some(&[121]))
            .unwrap();
        for field in save.attributes(save.player(121).unwrap()) {
            let row = preview
                .rows
                .iter()
                .find(|row| row.player_id == 121 && row.field.attribute_key() == Some(field.key));
            assert_eq!(field.edited, row.is_some());
            if let Some(row) = row {
                assert_eq!((field.original, field.value), (row.before, row.after));
            }
        }
        assert!(
            save.attributes(save.player(910).unwrap())
                .all(|field| !field.edited)
        );
        save.undo_quick_squad(preview.id).unwrap();
        assert!(
            save.attributes(save.player(121).unwrap())
                .all(|field| !field.edited)
        );
    }
    let preview = save
        .preview_quick_action(88, None, QuickSquadAction::AttributePreset(winger))
        .unwrap();
    save.stage_quick_selection(preview.id, Some(&[910]))
        .unwrap();
    assert!(
        save.attributes(save.player(910).unwrap())
            .any(|field| field.edited)
    );
    assert!(
        save.attributes(save.player(121).unwrap())
            .all(|field| !field.edited)
    );
    save.undo_quick_squad(preview.id).unwrap();
    save.undo_quick_squad(recovery.id).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let reread = Session::open(&copy).unwrap();
    let state = reread.squad_state(reread.player(121).unwrap());
    assert_eq!(
        (state.fitness, state.morale, state.match_fitness),
        (Some(9_500), 8, Some(6_200))
    );
    let output = fs::read(&copy).unwrap();
    let fitness_offset = Index::read(Cursor::new(&bytes), bytes.len() as u64)
        .unwrap()
        .block("injury.dat")
        .unwrap()
        .offset as usize;
    let mut expected = bytes;
    put_text(&mut expected, fitness_offset + 8, &9_500_i16.to_le_bytes());
    assert_eq!(output, expected);
}

#[test]
fn squad_and_contract_export_preserves_unrelated_bytes() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let lifecycle = dir.0.join("recall.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut base, staff + 82, 750_000);
    put32(&mut base, staff + 110, 1);
    put32(&mut base, staff + 220, 2);
    let mut blocks: Vec<_> = index
        .blocks()
        .map(|(name, block)| {
            let start = block.offset as usize;
            (name, &base[start..start + block.size as usize])
        })
        .collect();

    let mut fitness = [0; 31 * 3 + 4 + 2 * 48 + 10];
    for row in fitness[..31 * 3].as_chunks_mut::<31>().0 {
        put32(row, 0, 2001 << 16);
        put32(row, 4, 0);
        put_text(row, 8, &9000_i16.to_le_bytes());
        put_text(row, 10, &(-1_i16).to_le_bytes());
        put32(row, 14, -1);
    }
    put32(&mut fitness, 14, 0);
    put32(&mut fitness, 31 * 3, 2);
    let injury = &mut fitness[31 * 3 + 4..][..48];
    injury[0] = 26;
    put32(injury, 32, 2001 << 16);
    put_text(injury, 40, &[30, 0, 20, 0, 26, 0, 16, 0]);
    fitness[31 * 3 + 4 + 48] = u8::MAX;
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
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 15);
    blocks.extend([
        ("injury.dat", &fitness[..]),
        ("contract.dat", &contract[..]),
        ("general.dat", &general[..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();

    let mut session = Session::open(&source).unwrap();
    let player = session.player(121).unwrap();
    let original = SquadState {
        club_team: None,
        morale: 0,
        fitness: Some(9000),
        match_fitness: Some(-1),
        shirt_number: Some(7),
        squad_status: Some(2),
        transfer_status: Some(0),
        asking_price: Some(750_000),
        injury: Some(InjuryRecovery {
            kind: 26,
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
                new_suspension: None,
                contract: Some(terms.clone()),
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    let edited = SquadState {
        club_team: None,
        morale: 20,
        fitness: Some(8000),
        shirt_number: Some(49),
        squad_status: Some(7),
        transfer_status: Some(2),
        asking_price: Some(475_000),
        injury: Some(InjuryRecovery {
            kind: 26,
            full_days: 3,
            light_days: 2,
        }),
        ..original
    };
    let injury_days = |session: &Session| {
        session
            .recruitment_depth(Some(88), "442", false)
            .unwrap()
            .issues[0]
            .injury_days
    };
    assert_eq!(injury_days(&session), Some(26));
    stage(&mut session, edited).unwrap();
    assert_eq!(
        injury_days(&session),
        edited.injury.map(|injury| injury.full_days)
    );
    let heal = session
        .preview_quick_action(88, None, QuickSquadAction::Heal)
        .unwrap();
    assert_eq!(heal.rows.len(), 1);
    session.stage_quick_squad(heal.id).unwrap();
    let healed = session
        .pending_squad_state(session.player(121).unwrap())
        .unwrap();
    assert_eq!(healed.injury, None);
    assert_eq!(injury_days(&session), None);
    assert_eq!(healed.fitness, edited.fitness);
    session.undo_field(121, "squad:injury").unwrap();
    assert_eq!(
        session
            .pending_squad_state(session.player(121).unwrap())
            .unwrap(),
        edited
    );
    session.undo_field(121, "squad:asking_price").unwrap();
    assert_eq!(
        session.pending_squad_state(session.player(121).unwrap()),
        Some(SquadState {
            asking_price: original.asking_price,
            ..edited
        })
    );
    stage(&mut session, edited).unwrap();
    assert!(
        stage(
            &mut session,
            SquadState {
                asking_price: Some(-1),
                ..edited
            }
        )
        .is_err()
    );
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
                    kind: 26,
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

    let mut expected = bytes.clone();
    let index = Index::open(&source).unwrap();
    let player_start = index.block("player.dat").unwrap().offset as usize;
    let staff_start = index.block("staff.dat").unwrap().offset as usize;
    let injury_start = index.block("injury.dat").unwrap().offset as usize;
    let contract_start = index.block("contract.dat").unwrap().offset as usize + 29;
    expected[player_start + 69] = 20;
    put32(&mut expected, staff_start + 82, 475_000);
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

    let mut session = Session::open(&source).unwrap();
    let player = session.player(322).unwrap();
    assert!(session.can_add_injury(player));
    let squad = session.squad_state(player);
    let abilities = player.abilities;
    let add = |session: &mut Session, injury| {
        session.stage_player_profile(
            322,
            ProfileEdit {
                abilities,
                names: ["", "", ""],
                birth_date: "",
                nationalities: ["#0", "#0"],
                international: None,
                attributes: &[],
                preferences: None,
                squad_state: Some(SquadState {
                    injury: Some(injury),
                    ..squad
                }),
                suspensions: None,
                new_suspension: None,
                contract: None,
                trial_end: None,
                loan_end: None,
                loan_recall: false,
                loan_options: Default::default(),
                new_loan: None,
                release_compensation: None,
                transfer: None,
            },
        )
    };
    assert!(
        add(
            &mut session,
            InjuryRecovery {
                kind: 15,
                full_days: 2,
                light_days: 3
            }
        )
        .is_err()
    );
    let new_injury = InjuryRecovery {
        kind: 15,
        full_days: 10,
        light_days: 6,
    };
    assert!(
        add(
            &mut session,
            InjuryRecovery {
                kind: 81,
                ..new_injury
            }
        )
        .is_err()
    );
    add(&mut session, new_injury).unwrap();
    session.undo_field(322, "squad:injury").unwrap();
    assert_eq!(session.changed_players().count(), 0);
    add(&mut session, new_injury).unwrap();
    stage(
        &mut session,
        SquadState {
            injury: None,
            ..original
        },
    )
    .unwrap();
    session.undo_field(121, "squad:injury").unwrap();
    assert!(
        session
            .pending_squad_state(session.player(121).unwrap())
            .is_none()
    );
    stage(
        &mut session,
        SquadState {
            injury: None,
            ..original
        },
    )
    .unwrap();
    session.export(&lifecycle).unwrap();
    let reloaded = Session::open(&lifecycle).unwrap();
    assert_eq!(
        reloaded.squad_state(reloaded.player(121).unwrap()).injury,
        None
    );
    assert_eq!(
        reloaded.squad_state(reloaded.player(322).unwrap()).injury,
        Some(new_injury)
    );
    assert_eq!(fs::read(&source).unwrap(), bytes);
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
    assert_eq!(
        session
            .squad_state(session.player(322).unwrap())
            .asking_price,
        None
    );
    assert!(session.player(910).is_err());
}

#[test]
fn orders_filtered_players_before_pagination_using_prepared_abilities() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    fs::write(&path, fixture()).unwrap();
    let mut save = Session::open(&path).unwrap();
    let page = |save: &Session, order, club, start| {
        let page = save.find_players("", club, None, Some(order), start, 1);
        (page.total, page.items[0].id)
    };
    assert_eq!(
        page(&save, PlayerOrder::CurrentAscending, None, 0),
        (2, 322)
    );
    assert_eq!(
        page(&save, PlayerOrder::CurrentAscending, None, 1),
        (2, 121)
    );
    assert_eq!(
        page(&save, PlayerOrder::PotentialDescending, Some(88), 0),
        (1, 121)
    );
    save.stage(322, Abilities { ca: 180, pa: 195 }).unwrap();
    assert_eq!(
        page(&save, PlayerOrder::CurrentDescending, None, 0),
        (2, 322)
    );
    assert_eq!(
        page(&save, PlayerOrder::PotentialDescending, None, 0),
        (2, 322)
    );
}

#[test]
fn legend_modes_preview_export_and_undo_selected_fields() {
    use cm_save::PlayerTransformation::*;
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let original = fixture();
    fs::write(&path, &original).unwrap();
    let mut save = Session::open(&path).unwrap();
    let options = cm_save::LegendOptions {
        goalkeeping: true,
        ca: true,
        pa: true,
        technical: true,
        physical: true,
        mental: true,
        hidden: true,
        positions: true,
        feet: true,
    };
    for (preset, ca, pa, finishing, movement, pace, determination, foot, reputation) in [
        (TsigalkoOriginal(options), 70, 142, 20, 18, 17, 18, 3, 6500),
        (TsigalkoPeak(options), 142, 142, 20, 20, 17, 18, 3, 6500),
        (MadeiraOriginal(options), 85, 149, 16, 7, 16, 14, 17, 2250),
        (MadeiraPeak(options), 149, 149, 20, 10, 16, 14, 17, 2250),
        (SambaOriginal(options), 40, 141, 10, 9, 16, 17, 20, 3750),
        (SambaPeak(options), 141, 141, 17, 15, 16, 17, 20, 3750),
        (SaviolaOriginal(options), 173, 195, 17, 18, 18, 20, 15, 9000),
        (SaviolaPeak(options), 195, 195, 19, 19, 18, 20, 15, 9000),
        (AimarOriginal(options), 173, 195, 14, 15, 18, 20, 16, 8750),
        (AimarPeak(options), 195, 195, 16, 17, 18, 20, 16, 8750),
        (KerrOriginal(options), 123, 165, 7, 20, 12, 20, 20, 4750),
        (KerrPeak(options), 165, 165, 9, 20, 12, 20, 20, 4750),
        (
            BakirciogluOriginal(options),
            140,
            158,
            13,
            15,
            15,
            17,
            8,
            6406,
        ),
        (BakirciogluPeak(options), 158, 158, 14, 16, 15, 17, 8, 6406),
        (
            KallstromOriginal(options),
            149,
            171,
            12,
            12,
            11,
            19,
            20,
            4600,
        ),
        (KallstromPeak(options), 171, 171, 13, 13, 11, 19, 20, 4600),
        (WestOriginal(options), 150, 180, 11, 12, 16, 19, 12, 5750),
        (WestPeak(options), 180, 180, 13, 14, 16, 19, 12, 5750),
        (SaidOriginal(options), 125, 141, 7, 9, 15, 20, 20, 8800),
        (SaidPeak(options), 141, 141, 7, 10, 15, 20, 20, 8800),
        (ChiotisOriginal(options), 105, 175, 3, 3, 18, 19, 5, 6000),
        (ChiotisPeak(options), 175, 175, 3, 3, 18, 19, 5, 6000),
        (FreyOriginal(options), 153, 190, 5, 5, 17, 16, 4, 6000),
        (FreyPeak(options), 190, 190, 5, 5, 17, 16, 4, 6000),
    ] {
        let preview = save
            .preview_player_transformation(121, preset, true)
            .unwrap();
        let summary = preview.transformation.unwrap();
        assert_eq!((summary.ca.1, summary.pa.1), (ca, pa));
        let role = match preset {
            AimarOriginal(_) | AimarPeak(_) | BakirciogluOriginal(_) | BakirciogluPeak(_) => {
                "attackingMidfielder"
            }
            KerrOriginal(_) | KerrPeak(_) => "midfielder",
            KallstromOriginal(_) | KallstromPeak(_) => "attackingMidfielder",
            WestOriginal(_) | WestPeak(_) => "defender",
            SaidOriginal(_) | SaidPeak(_) => "sweeper",
            ChiotisOriginal(_) | ChiotisPeak(_) | FreyOriginal(_) | FreyPeak(_) => "goalkeeper",
            SaviolaOriginal(_) | SaviolaPeak(_) => "forward",
            _ => "striker",
        };
        assert_eq!(summary.role, role);
        save.stage_quick_squad(preview.id).unwrap();
        save.undo_quick_squad(preview.id).unwrap();
        assert!(save.pending(save.player(121).unwrap()).is_none());
        assert!(
            save.attributes(save.player(121).unwrap())
                .all(|a| !a.edited)
        );
        let preview = save
            .preview_player_transformation(121, preset, true)
            .unwrap();
        save.stage_quick_squad(preview.id).unwrap();
        let out = dir.0.join(format!("{}.sav", preset.key()));
        save.export(&out).unwrap();
        let copy = Session::open(&out).unwrap();
        let player = copy.player(121).unwrap();
        assert_eq!(player.abilities, Abilities { ca, pa });
        let rating = |key: &str| {
            copy.attributes(player)
                .find(|a| a.key == key)
                .unwrap()
                .value
        };
        match preset {
            SaidOriginal(_) | SaidPeak(_) => {
                assert_eq!(rating("sweeper"), 20);
                assert_eq!(rating("defender"), 20);
                assert_eq!(rating("defensive_midfielder"), 16);
                assert_eq!(rating("tackling"), if ca == pa { 20 } else { 19 });
            }
            FreyOriginal(_) | FreyPeak(_) => {
                assert_eq!(rating("goalkeeper"), 20);
                assert_eq!(rating("handling"), if ca == pa { 19 } else { 16 });
                assert_eq!(rating("reflexes"), if ca == pa { 19 } else { 16 });
                assert_eq!(rating("one_on_ones"), if ca == pa { 18 } else { 16 });
                assert_eq!(rating("current_reputation"), 7650);
            }
            ChiotisOriginal(_) | ChiotisPeak(_) => {
                assert_eq!(rating("goalkeeper"), 20);
                assert_eq!(rating("handling"), if ca == pa { 18 } else { 13 });
                assert_eq!(rating("reflexes"), if ca == pa { 18 } else { 13 });
                assert_eq!(rating("one_on_ones"), if ca == pa { 20 } else { 16 });
            }
            KallstromOriginal(_) => assert_eq!(rating("passing"), 15),
            KallstromPeak(_) => assert_eq!(rating("passing"), 17),
            WestOriginal(_) | WestPeak(_) => {
                assert_eq!(rating("defender"), 20);
                assert_eq!(rating("left_side"), 17);
                assert_eq!(rating("marking"), if ca == pa { 20 } else { 17 });
                assert_eq!(rating("tackling"), if ca == pa { 19 } else { 16 });
            }
            _ => {}
        }
        for (key, expected) in [
            ("finishing", finishing),
            ("movement", movement),
            ("pace", pace),
            ("determination", determination),
            (
                "attacker",
                match preset {
                    KerrOriginal(_) | KerrPeak(_) | AimarOriginal(_) | AimarPeak(_) => 1,
                    BakirciogluOriginal(_) | BakirciogluPeak(_) => 18,
                    KallstromOriginal(_) | KallstromPeak(_) => 17,
                    WestOriginal(_) | WestPeak(_) | FreyOriginal(_) | FreyPeak(_) => 1,
                    SaidOriginal(_) | SaidPeak(_) => 10,
                    ChiotisOriginal(_) | ChiotisPeak(_) => 0,
                    _ => 20,
                },
            ),
            (
                "attacking_midfielder",
                match preset {
                    TsigalkoOriginal(_) | TsigalkoPeak(_) | SaidOriginal(_) | SaidPeak(_)
                    | ChiotisOriginal(_) | ChiotisPeak(_) => 0,
                    AimarOriginal(_)
                    | AimarPeak(_)
                    | BakirciogluOriginal(_)
                    | BakirciogluPeak(_)
                    | KallstromOriginal(_)
                    | KallstromPeak(_) => 20,
                    _ => 1,
                },
            ),
            ("left_foot", foot),
            ("home_reputation", reputation),
        ] {
            assert_eq!(rating(key), expected, "{key}");
        }
        save = Session::open(&path).unwrap();
    }
    save.stage(121, Abilities { ca: 150, pa: 175 }).unwrap();
    let partial = TsigalkoOriginal(cm_save::LegendOptions {
        physical: true,
        ..Default::default()
    });
    let preview = save
        .preview_player_transformation(121, partial, false)
        .unwrap();
    let summary = preview.transformation.unwrap();
    assert_eq!((summary.ca, summary.pa), ((150, 150), (175, 175)));
    assert!(summary.attributes.iter().all(|(key, _, _)| {
        save.attributes(save.player(121).unwrap())
            .any(|a| a.key == *key && a.group == "Físicos")
    }));
    save.stage_quick_squad(preview.id).unwrap();
    save.undo_quick_squad(preview.id).unwrap();
    assert_eq!(
        save.pending(save.player(121).unwrap()),
        Some(Abilities { ca: 150, pa: 175 })
    );
    assert_eq!(fs::read(path).unwrap(), original);
}

#[test]
fn legend_goalkeeping_can_be_copied_without_changing_position_or_ability() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let offset = index.block("player.dat").unwrap().offset as usize;
    bytes[offset + 15] = 1;
    bytes[offset + 21] = 20;
    fs::write(&path, bytes).unwrap();
    let mut save = Session::open(&path).unwrap();
    let options = cm_save::LegendOptions {
        goalkeeping: true,
        ..Default::default()
    };
    for (preset, reflexes, one_on_ones) in [
        (cm_save::PlayerTransformation::ChiotisPeak(options), 18, 20),
        (cm_save::PlayerTransformation::FreyPeak(options), 19, 18),
    ] {
        let preview = save
            .preview_player_transformation(121, preset, false)
            .unwrap();
        save.stage_quick_squad(preview.id).unwrap();
        let player = save.player(121).unwrap();
        assert!(save.pending(player).is_none());
        for field in save.attributes(player) {
            match field.key {
                "goalkeeper" => assert_eq!(field.value, 1),
                "attacker" => assert_eq!(field.value, 20),
                "handling" | "reflexes" => assert_eq!(field.value, reflexes),
                "one_on_ones" => assert_eq!(field.value, one_on_ones),
                _ => assert!(!field.edited, "{}", field.key),
            }
        }
        save.undo_quick_squad(preview.id).unwrap();
        assert!(
            save.attributes(save.player(121).unwrap())
                .all(|a| !a.edited)
        );
    }
}

#[test]
fn player_transformations_stage_and_undo_as_one_edit() {
    use cm_save::PlayerTransformation::{Wonderkid, WorldClass};

    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    let player = index.block("player.dat").unwrap().offset as usize;
    put32(&mut bytes, staff + 16, (1980 << 16) | 194);
    put32(&mut bytes, staff + 110 + 16, (1979 << 16) | 194);
    bytes[player + 21] = 20;
    bytes[player + 39] = (-100_i8) as u8;
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut blocks: Vec<_> = [
        "club.dat",
        "staff.dat",
        "player.dat",
        "first_names.dat",
        "second_names.dat",
        "common_names.dat",
    ]
    .into_iter()
    .map(|name| {
        let block = index.block(name).unwrap();
        let start = block.offset as usize;
        (name, &bytes[start..start + block.size as usize])
    })
    .collect();
    blocks.push(("general.dat", &general));
    fs::write(&path, container(&blocks)).unwrap();
    let mut save = Session::open(&path).unwrap();
    save.stage(121, Abilities { ca: 150, pa: 175 }).unwrap();
    save.stage(322, Abilities { ca: 155, pa: 160 }).unwrap();
    assert_eq!(save.player_age(save.player(121).unwrap()), Some(21));
    assert_eq!(save.player_age(save.player(322).unwrap()), Some(22));
    assert!(
        save.preview_player_transformation(322, Wonderkid, false)
            .is_err()
    );
    let young = save
        .preview_player_transformation(121, Wonderkid, false)
        .unwrap();
    let summary = young.transformation.unwrap();
    assert_eq!(summary.ca, (150, 150));
    assert_eq!(summary.pa, (175, 185));
    assert_eq!(summary.role, "striker");
    assert!(
        summary
            .attributes
            .iter()
            .any(|&(key, before, after)| key == "finishing" && after > before)
    );
    assert!(save.stage_quick_selection(young.id, Some(&[121])).is_err());
    save.stage_quick_squad(young.id).unwrap();
    assert_eq!(save.player_age(save.player(121).unwrap()), Some(21));
    assert_eq!(save.pending(save.player(121).unwrap()).unwrap().pa, 185);
    save.undo_quick_squad(young.id).unwrap();
    assert_eq!(
        save.pending(save.player(121).unwrap()),
        Some(Abilities { ca: 150, pa: 175 })
    );

    let star = save
        .preview_player_transformation(322, WorldClass, true)
        .unwrap();
    let summary = star.transformation.unwrap();
    assert_eq!(summary.ca, (155, 175));
    assert_eq!(summary.pa, (160, 185));
    assert!(
        summary
            .attributes
            .iter()
            .any(|&(key, _, after)| key == "world_reputation" && after == 8000)
    );
    save.stage_quick_squad(star.id).unwrap();
    let player = save.player(322).unwrap();
    assert_eq!(save.player_age(player), Some(22));
    assert_eq!(
        (save.player_scout_rating(player) * 100.0).round() as i32,
        summary.scout.1
    );
    save.undo_quick_squad(star.id).unwrap();
    assert_eq!(
        save.pending(save.player(322).unwrap()),
        Some(Abilities { ca: 155, pa: 160 })
    );
    assert_eq!(
        save.pending(save.player(121).unwrap()),
        Some(Abilities { ca: 150, pa: 175 })
    );
    assert!(save.quick_squad_batches(322).next().is_none());
}

#[test]
fn advanced_player_filters_combine_effective_values_before_pagination() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    let players = index.block("player.dat").unwrap().offset as usize;
    let club = index.block("club.dat").unwrap().offset as usize;
    bytes[club + 128..club + 130].copy_from_slice(&6_000_u16.to_le_bytes());
    put32(&mut bytes, staff + 110, 1);
    for (staff, birth_year) in [(staff, 1980), (staff + 110, 1981)] {
        put32(&mut bytes, staff + 16, (birth_year << 16) | 194);
        put32(&mut bytes, staff + 26, 2);
        put32(&mut bytes, staff + 30, 7);
        put32(&mut bytes, staff + 57, 88);
    }
    for player in [players, players + 70] {
        bytes[player + 17] = 20;
        bytes[player + 24] = 20;
        bytes[player + 27] = 18;
        bytes[player + 13..player + 15].copy_from_slice(&5_000_u16.to_le_bytes());
    }
    let mut contracts = [0; 8 + 2 * 80];
    put32(&mut contracts, 4, 2);
    for (id, wage, clause) in [(0, 500, 2), (1, 800, 1)] {
        let row = &mut contracts[8 + id * 80..][..80];
        put32(row, 0, id as i32);
        put32(row, 4, 88);
        put32(row, 12, wage);
        put32(row, 33, 12_000);
        row[28] = clause;
        row[53] = 2;
        row[78] = 5;
        row[79] = 0x30;
    }
    let mut general = [0; 3952];
    put_text(&mut general, 2004, b"3.9.68");
    put32(&mut general, 3944, (2001 << 16) | 194);
    let mut blocks: Vec<_> = [
        "club.dat",
        "staff.dat",
        "player.dat",
        "first_names.dat",
        "second_names.dat",
        "common_names.dat",
    ]
    .into_iter()
    .map(|name| {
        let block = index.block(name).unwrap();
        let start = block.offset as usize;
        (name, &bytes[start..start + block.size as usize])
    })
    .collect();
    blocks.push(("general.dat", &general));
    blocks.push(("contract.dat", &contracts));
    fs::write(&path, container(&blocks)).unwrap();
    let mut save = Session::open(&path).unwrap();
    let filters = PlayerFilters {
        roles: &["defender"],
        sides: &["left"],
        nationality: Some(7),
        age: (Some(20), Some(21)),
        ca: (Some(144), None),
        pa: (None, Some(200)),
        affiliation: Some(PlayerAffiliation::AtClub),
        ..PlayerFilters::default()
    };
    let find = |save: &Session, query, start| {
        let page = save.filter_players(
            query,
            Some(88),
            Some(PlayerOrder::PotentialDescending),
            filters,
            start,
            1,
        );
        (page.total, page.items.first().map(|p| p.id))
    };
    assert_eq!(find(&save, "", 0), (1, Some(121)));
    assert_eq!(find(&save, "joao", 0), (1, Some(121)));
    let age_page = |order, start| {
        let page = save.filter_players(
            "",
            Some(88),
            Some(order),
            PlayerFilters {
                age: filters.age,
                ..PlayerFilters::default()
            },
            start,
            1,
        );
        (page.total, page.items[0].id)
    };
    assert_eq!(age_page(PlayerOrder::AgeAscending, 0), (2, 322));
    assert_eq!(age_page(PlayerOrder::AgeAscending, 1), (2, 121));
    assert_eq!(age_page(PlayerOrder::AgeDescending, 0), (2, 121));
    let mut missing_birth = fs::read(&path).unwrap();
    let missing_index =
        Index::read(Cursor::new(&missing_birth), missing_birth.len() as u64).unwrap();
    let missing_staff = missing_index.block("staff.dat").unwrap().offset as usize;
    missing_birth[missing_staff + 110 + 16..missing_staff + 110 + 26].fill(0);
    let missing_path = dir.0.join("copy.sav");
    fs::write(&missing_path, missing_birth).unwrap();
    let missing_save = Session::open(&missing_path).unwrap();
    assert_eq!(
        missing_save.player_age(missing_save.player(322).unwrap()),
        None
    );
    for order in [PlayerOrder::AgeAscending, PlayerOrder::AgeDescending] {
        let page =
            missing_save.filter_players("", Some(88), Some(order), PlayerFilters::default(), 1, 1);
        assert_eq!(page.items[0].id, 322);
    }
    let scout_page = |save: &Session, order, start| {
        let page = save.find_players("", Some(88), None, Some(order), start, 1);
        (page.total, page.items[0].id)
    };
    assert_eq!(
        scout_page(&save, PlayerOrder::ScoutRatingDescending, 0),
        (2, 121)
    );
    let throw_ins = [PlayerStatRange {
        key: "scout_throw_ins",
        bounds: (Some(18), Some(18)),
    }];
    let throw_filter = PlayerFilters {
        stat_ranges: &throw_ins,
        ..PlayerFilters::default()
    };
    assert_eq!(
        save.filter_players("", None, None, throw_filter, 0, 1)
            .total,
        0
    );
    save.stage(322, Abilities { ca: 175, pa: 195 }).unwrap();
    assert_eq!(
        scout_page(&save, PlayerOrder::ScoutRatingDescending, 0),
        (2, 322)
    );
    assert_eq!(
        scout_page(&save, PlayerOrder::ScoutRatingDescending, 1),
        (2, 121)
    );
    assert_eq!(
        scout_page(&save, PlayerOrder::ScoutRatingAscending, 0),
        (2, 121)
    );
    let page = save.filter_players("", None, None, throw_filter, 0, 1);
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, 322);
    assert_eq!(find(&save, "", 0), (2, Some(322)));
    assert_eq!(find(&save, "", 1), (2, Some(121)));
    let stat_ranges = [
        PlayerStatRange {
            key: "acceleration",
            bounds: (Some(18), Some(18)),
        },
        PlayerStatRange {
            key: "world_reputation",
            bounds: (Some(5_000), None),
        },
        PlayerStatRange {
            key: "club_reputation",
            bounds: (None, Some(6_000)),
        },
    ];
    let contract = PlayerContractFilters {
        kind: Some("fixed"),
        hours: Some("full"),
        squad_status: Some(3),
        transfer_status: Some(1),
        clauses: [3, 0, 0, 0],
        release_fee: (Some(12_000), Some(12_000)),
        wage: (None, Some(500)),
        ..PlayerContractFilters::default()
    };
    let query = PlayerFilters {
        contract,
        stat_ranges: &stat_ranges,
        ..filters
    };
    let page = save.filter_players(
        "",
        None,
        Some(PlayerOrder::PotentialDescending),
        query,
        0,
        1,
    );
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, 121);
    let untriggered = PlayerContractFilters {
        clauses: [2, 0, 0, 0],
        wage: (None, None),
        ..contract
    };
    let page = save.filter_players(
        "",
        None,
        None,
        PlayerFilters {
            contract: untriggered,
            ..query
        },
        0,
        1,
    );
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, 322);
    assert_eq!(
        save.filter_players(
            "",
            None,
            None,
            PlayerFilters {
                sides: &["right"],
                ..filters
            },
            0,
            1
        )
        .total,
        0
    );
}

#[test]
fn player_filter_combines_any_role_with_any_side_before_paging() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let first = index.block("player.dat").unwrap().offset as usize;
    for (offset, role, side) in [(first, 17, 24), (first + 70, 19, 23)] {
        bytes[offset + 15..offset + 27].fill(0);
        bytes[offset + role] = 20;
        bytes[offset + side] = 20;
    }
    bytes[first + 19] = 20;
    fs::write(&path, bytes).unwrap();
    let save = Session::open(&path).unwrap();
    let find = |roles: &[&str], sides: &[&str], start| {
        let page = save.filter_players(
            "",
            None,
            None,
            PlayerFilters {
                roles,
                sides,
                ..Default::default()
            },
            start,
            1,
        );
        (page.total, page.items.first().map(|p| p.id))
    };
    let roles = ["defender", "midfielder"];
    let sides = ["right", "left"];
    assert_eq!(find(&roles, &sides, 0), (2, Some(121)));
    assert_eq!(find(&roles, &sides, 1), (2, Some(322)));
    assert_eq!(find(&[], &["right"], 0), (1, Some(322)));
    assert_eq!(find(&["defender"], &[], 0), (1, Some(121)));
    assert_eq!(find(&["defender"], &["right"], 0), (0, None));
    assert_eq!(find(&roles, &["centre"], 0), (0, None));
    assert_eq!(find(&["striker", "goalkeeper"], &sides, 0), (0, None));
}

#[test]
fn orders_squad_names_and_effective_positions_before_pagination() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let mut bytes = fixture();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let players = index.block("player.dat").unwrap().offset as usize;
    let staff = index.block("staff.dat").unwrap().offset as usize;
    put32(&mut bytes, staff + 110 + 57, 88);
    bytes[players + 15] = 14; // Just below the goalkeeper threshold.
    bytes[players + 21] = 20; // Striker.
    bytes[players + 70 + 17] = 20; // Defender.
    fs::write(&path, bytes).unwrap();
    let mut save = Session::open(&path).unwrap();
    let player_at = |save: &Session, order, start| {
        let page = save.find_players("", Some(88), None, order, start, 1);
        assert_eq!(page.total, 2);
        page.items[0].id
    };

    let keeper_need = |save: &Session| {
        let plan = save
            .squad_plan(88, "442", cm_save::PlanSection::Advice, false, 0)
            .unwrap();
        plan.needs
            .iter()
            .find(|need| need.position == "goalkeeper")
            .map(|need| need.reason)
    };
    assert_eq!(keeper_need(&save), Some("starter"));
    assert!(!save.has_pending_changes());
    assert_eq!(player_at(&save, None, 0), 121);
    assert_eq!(player_at(&save, Some(PlayerOrder::NameDescending), 0), 322);
    assert_eq!(
        player_at(&save, Some(PlayerOrder::PositionAscending), 0),
        322
    );
    assert_eq!(
        player_at(&save, Some(PlayerOrder::PositionAscending), 1),
        121
    );
    assert_eq!(
        player_at(&save, Some(PlayerOrder::PositionDescending), 0),
        121
    );

    save.stage_with_attributes(
        121,
        Abilities { ca: 144, pa: 180 },
        ["João", "", ""],
        "",
        ["#0", "#0"],
        &[("goalkeeper", 20)],
    )
    .unwrap();
    assert_eq!(
        player_at(&save, Some(PlayerOrder::PositionAscending), 0),
        121
    );
    assert_eq!(keeper_need(&save), Some("backup"));
    save.undo_field(121, "attribute:goalkeeper").unwrap();
    assert_eq!(keeper_need(&save), Some("starter"));
    assert!(!save.has_pending_changes());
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
    let occupied = dir.0.join("occupied.sav");
    fs::write(&occupied, b"another save").unwrap();
    assert!(matches!(
        session.export(&occupied),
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
    assert_eq!(fs::read(&occupied).unwrap(), b"another save");
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 3);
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
    assert!(!session.has_pending_changes());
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
    assert!(session.changes().is_empty());
    assert!(session.club_changes().is_empty());
    assert!(session.changed_players().map(|player| player.id).eq([121]));
    assert!(session.has_pending_changes());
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
        new_suspension: None,
        contract: None,
        trial_end: None,
        loan_end: None,
        loan_recall: false,
        loan_options: Default::default(),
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

fn stage_test_preferences(
    save: &mut Session,
    preferences: PreferenceIds,
    abilities: Abilities,
) -> cm_save::Result<()> {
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
            new_suspension: None,
            contract: None,
            trial_end: None,
            loan_end: None,
            loan_recall: false,
            loan_options: Default::default(),
            new_loan: None,
            release_compensation: None,
            transfer: None,
        },
    )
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
    let stage = stage_test_preferences;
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

#[test]
fn competition_dates_check_both_clubs_and_preserve_every_other_byte() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, block)| (name, &base[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut clubs = [0; 581 * 3];
    for (id, row) in clubs.chunks_exact_mut(581).enumerate() {
        put32(row, 0, id as i32);
        put_text(row, 4, format!("Team {id}").as_bytes());
    }
    let mut general = [0; 3952];
    put32(&mut general, 3944, 2001 << 16);
    let mut competitions = [0; 214];
    put_text(&mut competitions, 4, b"National League");
    put32(&mut competitions, 107, 1);
    put_text(&mut competitions, 111, b"National Cup");
    let mut fixtures = [0; 4 + 79 * 5];
    put32(&mut fixtures, 0, 5);
    for (row, (competition, home, away, day)) in fixtures[4..].chunks_exact_mut(79).zip([
        (0, 0, 1, 5),
        (1, 2, 0, 6),
        (1, 1, 2, 7),
        (0, 1, 0, 8),
        (0, 1, 0, 9),
    ]) {
        put32(row, 0, competition);
        put32(row, 8, -1);
        put32(row, 12, home);
        put32(row, 16, away);
        put_text(row, 40, &2001_i16.to_le_bytes());
        put_text(row, 42, &[day, 0]);
        put32(row, 44, 2001);
        row[67..71].fill(255);
    }
    fixtures[4 + 3 * 79 + 67..][..2].copy_from_slice(&[2, 1]);
    fixtures[4 + 4 * 79 + 67] = 254;
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general),
        ("club_comp.dat", &competitions),
        ("fixtures_2001.tmp", &fixtures),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    assert_eq!(session.find_competitions("cup", 0).total, 1);
    let calendar = session.competition_calendar(0, None, false, 0).unwrap();
    assert_eq!((calendar.clubs, calendar.total), (2, 2));
    let filter = |s: &mut Session, query: &str, future| {
        s.filtered_competition_calendar(1, None, future, 0, query, None)
            .unwrap()
    };
    assert_eq!(filter(&mut session, " TEAM 2 ", false).total, 2);
    assert_eq!(filter(&mut session, "team 0", true).total, 1);
    assert_eq!(filter(&mut session, "no such club", false).total, 0);
    assert_eq!(calendar.games[1].score, Some([2, 1]));
    assert!(!calendar.games[1].editable);
    assert!(
        session
            .stage_fixture_date(0, "2001_3", 1, 0, "2001-01-15")
            .is_err()
    );
    assert!(
        session
            .stage_fixture_date(0, "2001_0", 1, 0, "2001-01-15")
            .is_err()
    );
    assert!(
        session
            .competition_edit_target(0, "fixture_date_2001_0")
            .is_err()
    );
    for date in ["2001-01-01", "2001-01-07", "2001-01-08", "2002-01-10"] {
        assert!(session.stage_fixture_date(0, "2001_0", 0, 1, date).is_err());
    }
    session
        .stage_fixture_date(0, "2001_0", 0, 1, "2001-01-15")
        .unwrap();
    assert_eq!(
        session
            .competition_edit_target(0, "fixture_date_2001_0")
            .unwrap()
            .id,
        0
    );
    assert!(
        session
            .competition_edit_target(1, "fixture_date_2001_0")
            .is_err()
    );
    let focused = session
        .filtered_competition_calendar(0, None, false, 20, "", Some("2001_0"))
        .unwrap();
    assert_eq!(focused.start, 0);
    assert_eq!(focused.games[1].key, "2001_0");
    assert!(focused.games[1].pending);
    assert!(
        session
            .stage_fixture_date(1, "2001_1", 2, 0, "2001-01-15")
            .is_err()
    );
    assert!(
        session
            .stage_fixture_date(1, "2001_1", 2, 0, "2001-01-06")
            .is_err()
    );
    assert_eq!(session.club_changes().len(), 1);
    assert!(session.export(&source).is_err());
    assert!(session.has_pending_changes());
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let mut expected = bytes;
    let offset = Index::open(&source)
        .unwrap()
        .block("fixtures_2001.tmp")
        .unwrap()
        .offset as usize;
    expected[offset + 4 + 42] = 14;
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let mut reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened
            .competition_calendar(0, None, true, 0)
            .unwrap()
            .games[0]
            .date,
        "2001-01-15"
    );
    assert!(!session.has_pending_changes());
    session
        .stage_fixture_date(0, "2001_0", 0, 1, "2001-01-15")
        .unwrap();
    session.stage(121, Abilities { ca: 150, pa: 180 }).unwrap();
    session
        .undo_club_field(0, "fixture_date_2001_0", None)
        .unwrap();
    assert!(session.has_pending_changes());
    assert_eq!(
        session
            .competition_calendar(0, None, true, 0)
            .unwrap()
            .games[0]
            .date,
        "2001-01-06"
    );
    put32(&mut expected, offset, i32::MAX);
    let malformed = dir.0.join("malformed.sav");
    fs::write(&malformed, expected).unwrap();
    let mut broken = Session::open(&malformed).unwrap();
    assert!(broken.competition_calendar(0, None, false, 0).is_err());
}

fn english_leagues() -> Vec<u8> {
    english_tiers(8)
}

fn english_tiers(last: usize) -> Vec<u8> {
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, block)| (name, &base[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut clubs = vec![0; 581 * (20 + 24 * (last - 7))];
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 210);
    put_text(&mut general, 2004, b"3.9.68");
    let mut competitions = vec![0; 107 * (last + 1)];
    for id in 0..=last {
        put32(&mut competitions, id * 107, id as i32);
    }
    let mut matches = (380 + 552 * (last as u32 - 7)).to_le_bytes().to_vec();
    let mut leagues = Vec::new();
    for (division, first, count, name) in [
        (7, 0, 20, "English Premier Division_7.tmp"),
        (8, 20, 24, "English First Division_8.tmp"),
        (9, 44, 24, "English Second Division_9.tmp"),
        (10, 68, 24, "English Third Division_10.tmp"),
    ]
    .into_iter()
    .take(last - 6)
    {
        put_text(
            &mut competitions,
            division as usize * 107 + 4,
            name.split('_').next().unwrap().as_bytes(),
        );
        put32(&mut competitions, division as usize * 107 + 93, 61);
        let state = 92 + count * 118 + 16 + 1440;
        let table = state + 130 * count - 34;
        let mut data = vec![0; table + count * 59 + 4];
        put_text(&mut data, 0, name.as_bytes());
        for (pos, value) in [
            (80, 1),
            (84, count as i32),
            (88, count as i32),
            (state + 55, division),
        ] {
            put32(&mut data, pos, value);
        }
        data[state + 45] = 2;
        data[state + 47] = count as u8;
        data[state + 51..state + 53].copy_from_slice(&[2, 1]);
        data[state + 59] = 2 * (count as u8 - 1);
        data[state + 61..state + 67].copy_from_slice(&[3, 1, 2, 1, 2, 3]);
        if division > 7 {
            data[state + 68] = if division == 10 { 3 } else { 2 };
            data[state + 69] = 4;
        }
        data[state + 71] = match division {
            9 => 4,
            10 => 1,
            _ => 3,
        };
        data[state + 72] = 3;
        put_text(&mut data, state + 49, &2001_u16.to_le_bytes());

        for (id, row) in clubs
            .chunks_exact_mut(581)
            .skip(first)
            .take(count)
            .enumerate()
        {
            put32(row, 0, (first + id) as i32);
            put_text(row, 4, format!("Team {}", first + id).as_bytes());
            put32(row, 83, 61);
            put32(row, 87, division);
            put32(&mut data, 92 + 118 * id, (first + id) as i32);
            put32(&mut data, table + 59 * id, (first + id) as i32);
            data[table + 59 * id + 4] = id as u8;
            for other in 0..count {
                if other == id {
                    continue;
                }
                let mut game = [0; 79];
                put32(&mut game, 0, division);
                put32(&mut game, 8, -1);
                put32(&mut game, 12, (first + id) as i32);
                put32(&mut game, 16, (first + other) as i32);
                put32(&mut game, 40, 2001 + (230 << 16));
                put32(&mut game, 44, 2001);
                game[67..71].fill(255);
                matches.extend(game);
            }
        }

        leagues.push((name, data));
    }
    blocks.extend(leagues.iter().map(|(name, data)| (*name, data.as_slice())));
    blocks.extend([
        ("club.dat", clubs.as_slice()),
        ("general.dat", &general),
        ("club_comp.dat", &competitions),
        ("fixtures_2001.tmp", &matches),
    ]);
    container(&blocks)
}

#[test]
fn linked_movement_simulation_blocks_export_and_allows_restoring_standard_places() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let bytes = english_leagues();
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    let rule = session
        .competition_calendar(7, None, false, 0)
        .unwrap()
        .movement
        .unwrap();
    assert_eq!((rule.direct, rule.playoff, rule.pending), (2, 4, false));
    let historical = session
        .competition_calendar(7, Some("2000 · 0 / 255"), false, 0)
        .unwrap();
    assert!(historical.standings.is_empty() && historical.movement.is_none());
    assert!(
        session
            .competition_calendar(7, Some("2001 · 0 / 0"), false, 0)
            .unwrap()
            .movement
            .is_some()
    );
    for (id, count) in [(6, 2), (8, 3), (7, 0), (7, 5), (i32::MAX, 2)] {
        assert!(session.stage_league_movement(id, count).is_err());
    }
    session.stage_points_deduction(7, 0, 4).unwrap();
    assert_eq!(
        session
            .competition_edit_target(0, "points_deduction")
            .unwrap()
            .id,
        7
    );
    assert_eq!(rule.restore_only, Some(2));
    session.stage_league_movement(7, 1).unwrap();
    assert!(session.export(&copy).is_err());
    session.stage_league_movement(7, 4).unwrap();
    let effects = session.league_impacts().unwrap();
    assert_eq!(effects.len(), 2);
    assert_eq!(effects[0].relegation, Some([3, 5]));
    assert_eq!(effects[1].promotion, Some([2, 4]));
    assert_eq!(effects[1].playoffs, Some(4));
    let row = effects[0].standings.iter().find(|row| row.id == 0).unwrap();
    assert_eq!(row.saved_points - row.points, 4);
    assert_eq!(session.club_changes().len(), 2);
    assert!(session.export(&copy).is_err());
    assert!(!copy.exists());
    assert_eq!(session.club_changes().len(), 2);
    session
        .undo_club_field(-7, "league_movement_preview", None)
        .unwrap();
    assert_eq!(session.club_changes().len(), 1);
    let effects = session.league_impacts().unwrap();
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0].relegation, Some([3, 3]));
    session.discard();
    assert!(session.league_impacts().unwrap().is_empty());
    assert!(!session.has_pending_changes());
    session.stage_league_movement(7, 3).unwrap();
    assert_eq!(session.club_changes()[0].field, "league_movement_preview");
    assert!(
        session
            .export(&copy)
            .unwrap_err()
            .to_string()
            .contains("3.9.68")
    );
    assert!(!copy.exists());
    assert_eq!(session.club_changes().len(), 1);
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let mut expected = bytes.clone();
    let index = Index::open(&source).unwrap();
    let top = index
        .block("English Premier Division_7.tmp")
        .unwrap()
        .offset as usize
        + 92
        + 20 * 118
        + 16
        + 1440;
    let bottom = index.block("English First Division_8.tmp").unwrap().offset as usize
        + 92
        + 24 * 118
        + 16
        + 1440;
    expected[top + 71] = 4;
    expected[bottom + 68] = 3;
    let altered = dir.0.join("linked.sav");
    fs::write(&altered, &expected).unwrap();
    let mut reopened = Session::open(&altered).unwrap();
    let rule = reopened
        .competition_calendar(7, None, false, 0)
        .unwrap()
        .movement
        .unwrap();
    assert_eq!((rule.direct, rule.playoff, rule.pending), (3, 4, false));
    reopened.stage_league_movement(7, 1).unwrap();
    reopened.stage_league_movement(7, 3).unwrap();
    assert!(!reopened.has_pending_changes());
    reopened.stage_league_movement(7, 2).unwrap();
    assert_eq!(reopened.club_changes()[0].field, "league_movement");
    reopened.export(&copy).unwrap();
    assert_eq!(fs::read(&copy).unwrap(), bytes);
    assert_eq!(fs::read(&altered).unwrap(), expected);
    for field in [
        top + 71,
        bottom + 68,
        bottom + 69,
        bottom + 72,
        top + 51,
        bottom + 59,
    ] {
        let mut broken = expected.clone();
        broken[field] = 0;
        let bad = dir.0.join("malformed.sav");
        fs::write(&bad, broken).unwrap();
        let mut session = Session::open(&bad).unwrap();
        assert!(session.stage_league_movement(7, 2).is_err());
        assert!(!session.has_pending_changes());
    }
}

#[test]
fn league_edits_require_results_to_match_both_venue_records() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let mut bytes = english_leagues();
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let game = index.block("fixtures_2001.tmp").unwrap().offset as usize + 4;
    let table = index
        .block("English Premier Division_7.tmp")
        .unwrap()
        .offset as usize
        + 92
        + 20 * 118
        + 16
        + 1440
        + 130 * 20
        - 34;
    // Team 0 beat Team 1 at home. A legitimate deduction must not mask the score.
    bytes[game + 67..game + 71].copy_from_slice(&[2, 1, 0, 0]);
    let win = [1, 1, 0, 0, 2, 0, 1, 0, 3, 0];
    let loss = [1, 0, 0, 1, 1, 0, 2, 0, 0, 0];
    for (start, row) in [(17, win), (31, win), (59 + 17, loss), (59 + 45, loss)] {
        put_text(&mut bytes, table + start, &row);
    }
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    session.stage_points_deduction(7, 0, 1).unwrap();
    let copy = dir.0.join("copy.sav");
    session.export(&copy).unwrap();
    let mut reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened
            .competition_calendar(7, None, false, 0)
            .unwrap()
            .standings[0]
            .points,
        2
    );
    reopened.stage_points_deduction(7, 0, 0).unwrap();
    for (case, score) in [[3, 1], [1, 2], [2, 255], [2, 1]].into_iter().enumerate() {
        let bad = dir.0.join("malformed.sav");
        let mut inconsistent = bytes.clone();
        inconsistent[game + 67..game + 69].copy_from_slice(&score);
        if case == 3 {
            // Preserve league totals and the score, but switch the home and away teams.
            put32(&mut inconsistent, game + 12, 1);
            put32(&mut inconsistent, game + 16, 0);
            inconsistent[game + 67..game + 69].copy_from_slice(&[1, 2]);
            let reverse = game + 19 * 79;
            put32(&mut inconsistent, reverse + 12, 0);
            put32(&mut inconsistent, reverse + 16, 1);
        }
        fs::write(&bad, inconsistent).unwrap();
        let mut broken = Session::open(&bad).unwrap();
        let calendar = broken.competition_calendar(7, None, false, 0).unwrap();
        assert!(calendar.standings.is_empty());
        if case != 2 {
            assert_eq!(calendar.standings_conflict.as_deref(), Some("Team 0"));
        }
        assert!(!calendar.games.is_empty());
        assert!(broken.stage_points_deduction(7, 0, 1).is_err());
        assert!(broken.stage_league_ranking(7, vec![3, 1, 2]).is_err());
        assert!(broken.stage_league_movement(7, 3).is_err());
        assert!(!broken.has_pending_changes());
    }
}

#[test]
fn deductions_change_only_total_and_away_points_and_round_trip() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let bytes = english_leagues();
    let name = "English Premier Division_7.tmp";
    let table = 92 + 20 * 118 + 16 + 1440 + 130 * 20 - 34;
    fs::write(&source, &bytes).unwrap();
    let mut session = Session::open(&source).unwrap();
    assert!(session.stage_points_deduction(7, 0, -1).is_err());
    assert!(session.stage_points_deduction(7, 20, 4).is_err());
    session.stage_points_deduction(7, 0, 6).unwrap();
    session.stage_points_deduction(7, 0, 4).unwrap();
    let preview = session.competition_calendar(7, None, false, 0).unwrap();
    assert_eq!(preview.standings[0].points, -4);
    assert!(preview.standings[0].pending);
    assert_eq!(session.club_changes().len(), 1);
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let offset = Index::open(&source).unwrap().block(name).unwrap().offset as usize + table;
    let mut expected = bytes;
    for field in [25, 53] {
        put_text(&mut expected, offset + field, &(-4_i16).to_le_bytes());
    }
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let mut reopened = Session::open(&copy).unwrap();
    reopened.stage_points_deduction(7, 0, 0).unwrap();
    assert_eq!(
        reopened
            .competition_calendar(7, None, false, 0)
            .unwrap()
            .standings[0]
            .points,
        0
    );
    reopened
        .undo_club_field(0, "points_deduction", None)
        .unwrap();
    assert!(!reopened.has_pending_changes());
    expected[offset + 39] = 1;
    let malformed = dir.0.join("malformed.sav");
    fs::write(&malformed, expected).unwrap();
    let mut broken = Session::open(&malformed).unwrap();
    assert!(broken.stage_points_deduction(7, 0, 0).is_err());
}

#[test]
fn cup_replacements_follow_draw_order_and_preserve_unrelated_fields() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, block)| (name, &base[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut clubs = [0; 581 * 6];
    for (id, row) in clubs.chunks_exact_mut(581).enumerate() {
        put32(row, 0, id as i32);
        put_text(row, 4, format!("Club {id}").as_bytes());
        put32(row, 83, 61);
        put32(row, 87, if id == 5 { 8 } else { 7 });
    }
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 194);
    put_text(&mut general, 2004, b"3.9.68");
    let mut comps = vec![0; 354 * 107];
    for id in 0..354 {
        put32(&mut comps, id * 107, id as i32);
    }
    put_text(&mut comps, 7 * 107 + 4, b"English Premier Division");
    put_text(&mut comps, 353 * 107 + 4, b"English Charity Shield");
    let name = "English Charity Shield_353.tmp";
    let mut cup = [0; 1781];
    put_text(&mut cup, 0, name.as_bytes());
    for (offset, value) in [
        (80, 1),
        (1570, 1 + (2 << 16)),
        (1574, 2001),
        (1595, 353),
        (1602, 223),
        (1627, 2),
        (1703, 1),
        (1709, 0),
        (1715, 1),
    ] {
        put32(&mut cup, offset, value);
    }
    let mut fixtures = [0; 4 + 3 * 79];
    put32(&mut fixtures, 0, 3);
    for (row, (id, a, b, day)) in
        fixtures[4..]
            .chunks_exact_mut(79)
            .zip([(353, 0, 1, 223), (7, 2, 5, 223), (7, 3, 4, 226)])
    {
        put32(row, 0, id);
        put32(row, 8, -1);
        put32(row, 12, a);
        put32(row, 16, b);
        put32(row, 40, 2001 + (day << 16));
        put32(row, 44, 2001);
        row[66..71].fill(255);
    }
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general),
        ("club_comp.dat", &comps),
        (name, &cup),
        ("fixtures_2001.tmp", &fixtures),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let index = Index::open(&source).unwrap();
    let f = index.block("fixtures_2001.tmp").unwrap().offset as usize + 4;
    let c = index.block(name).unwrap().offset as usize;
    let mut session = Session::open(&source).unwrap();
    for pair in [[1, 1], [3, 3], [2, 1], [0, 5], [0, 999]] {
        assert!(session.stage_cup_entries(353, pair).is_err());
    }
    session.stage_cup_entries(353, [3, 4]).unwrap();
    let calendar = session.competition_calendar(353, None, false, 0).unwrap();
    assert_eq!(calendar.entries.unwrap().selected, [3, 4]);
    assert_eq!(
        (calendar.games[0].home.id, calendar.games[0].away.id),
        (3, 4)
    );
    assert!(calendar.games[0].pending && !calendar.games[0].editable);
    assert!(
        session
            .stage_fixture_date(7, "2001_2", 3, 4, "2001-08-12")
            .is_err()
    );
    assert!(
        session
            .stage_fixture_date(353, "2001_0", 0, 1, "2001-08-13")
            .is_err()
    );
    session.undo_club_field(-353, "cup_entries", None).unwrap();
    assert!(!session.has_pending_changes());
    session
        .stage_fixture_date(7, "2001_2", 3, 4, "2001-08-12")
        .unwrap();
    assert!(session.stage_cup_entries(353, [3, 4]).is_err());
    session.discard();
    session.stage_cup_entries(353, [3, 4]).unwrap();
    session.export(&copy).unwrap();
    let mut expected = bytes.clone();
    for (offset, id) in [(c + 1709, 3), (c + 1703, 4), (f + 12, 3), (f + 16, 4)] {
        put32(&mut expected, offset, id);
    }
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let mut reopened = Session::open(&copy).unwrap();
    assert_eq!(
        reopened
            .competition_calendar(353, None, false, 0)
            .unwrap()
            .entries
            .unwrap()
            .selected,
        [3, 4]
    );
    session.discard();
    session
        .stage_fixture_date(353, "2001_0", 0, 1, "2001-08-13")
        .unwrap();
    assert!(session.stage_cup_entries(353, [3, 4]).is_err());
    let moved = dir.0.join("linked.sav");
    session.export(&moved).unwrap();
    let mut expected = bytes.clone();
    expected[c + 1602] = 224;
    expected[f + 42] = 224;
    assert_eq!(fs::read(&moved).unwrap(), expected);
    for (competition, nation, patched) in [
        (91, 74, true),
        (96, 70, true),
        (99, 150, true),
        (243, 8, true),
        (270, 27, true),
        (312, 201, true),
        (205, 170, true),
        (325, 27, false),
        (428, 8, true),
        (270, 8, true),
        (270, 27, false),
    ] {
        let dir = FixtureDir::new();
        let path = dir.0.join("test.sav");
        let output = dir.0.join("copy.sav");
        let mut data = blocks
            .iter()
            .copied()
            .filter(|(key, _)| {
                !matches!(
                    *key,
                    "club.dat" | "club_comp.dat" | "fixtures_2001.tmp" | "general.dat"
                ) && *key != name
            })
            .collect::<Vec<_>>();
        let mut new_clubs = clubs;
        for row in new_clubs.chunks_exact_mut(581) {
            put32(row, 83, nation);
        }
        let mut new_general = general;
        if patched {
            put_text(&mut new_general, 2004, b"26/27 V1.1");
        }
        let mut new_comp = comps.clone();
        new_comp.resize(429 * 107, 0);
        for i in 354..429 {
            put32(&mut new_comp, 107 * i, i as i32);
        }
        put_text(&mut new_comp, competition * 107 + 4, b"Super Cup");
        let mut new_cup = cup;
        let file = format!("Super Cup_{competition}.tmp");
        new_cup[..80].fill(0);
        put_text(&mut new_cup, 0, file.as_bytes());
        put32(&mut new_cup, 1595, competition as i32);
        let mut schedule = fixtures;
        put32(&mut schedule, 4, competition as i32);
        data.extend([
            ("club.dat", &new_clubs[..]),
            ("club_comp.dat", &new_comp[..]),
            ("general.dat", &new_general[..]),
            ("fixtures_2001.tmp", &schedule[..]),
            (file.as_str(), &new_cup[..]),
        ]);
        if competition == 325 {
            let duplicate = dir.0.join("duplicate-final.sav");
            let mut translated = new_cup;
            let name = "Intercontinental Cup_325.tmp";
            translated[..80].fill(0);
            put_text(&mut translated, 0, name.as_bytes());
            translated.swap(1715, 1717);
            let mut ambiguous = data.clone();
            ambiguous.push((name, &translated[..]));
            fs::write(&duplicate, container(&ambiguous)).unwrap();
            let mut blocked = Session::open(&duplicate).unwrap();
            let calendar = blocked.competition_calendar(325, None, false, 0).unwrap();
            assert!(!calendar.games[0].editable);
            assert!(blocked.stage_cup_entries(325, [3, 4]).is_err());
            assert!(
                blocked
                    .stage_fixture_date(325, "2001_0", 0, 1, "2001-08-13")
                    .is_err()
            );
            assert!(!blocked.has_pending_changes());
        }
        let mut expected = container(&data);
        fs::write(&path, &expected).unwrap();
        let mut sample = Session::open(&path).unwrap();
        let id = competition as i32;
        let can_edit = competition != 428 && (competition != 270 || (nation == 27 && patched));
        assert_eq!(
            sample
                .competition_calendar(id, None, false, 0)
                .unwrap()
                .games[0]
                .editable,
            can_edit
        );
        assert_eq!(sample.stage_cup_entries(id, [3, 4]).is_ok(), can_edit);
        sample.discard();
        assert_eq!(
            sample
                .stage_fixture_date(id, "2001_0", 0, 1, "2001-08-13")
                .is_ok(),
            can_edit
        );
        if can_edit {
            sample.export(&output).unwrap();
            let idx = Index::open(&path).unwrap();
            expected[idx.block(&file).unwrap().offset as usize + 1602] = 224;
            expected[idx.block("fixtures_2001.tmp").unwrap().offset as usize + 4 + 42] = 224;
            assert_eq!(fs::read(&output).unwrap(), expected);
        }
    }
    for (field, value) in [
        (c + 1715, 0),
        (c + 1703, 3),
        (c + 1572, 3),
        (f + 67, 2),
        (f + 8, 0),
        (c + 1602, 224),
    ] {
        let bad = dir.0.join("malformed.sav");
        let mut invalid = bytes.clone();
        invalid[field] = value;
        fs::write(&bad, invalid).unwrap();
        let mut broken = Session::open(&bad).unwrap();
        assert!(broken.stage_cup_entries(353, [3, 4]).is_err());
        assert!(!broken.has_pending_changes());
    }
    assert_eq!(fs::read(source).unwrap(), bytes);
}

#[test]
fn ranking_edits_preserve_unknown_suffixes_and_other_rules() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut bytes = english_leagues();
    fs::write(&source, &bytes).unwrap();
    let index = Index::open(&source).unwrap();
    let rank = index
        .block("English Premier Division_7.tmp")
        .unwrap()
        .offset as usize
        + 92
        + 20 * 118
        + 16
        + 1440
        + 64;
    let mut session = Session::open(&source).unwrap();
    for invalid in [
        vec![],
        vec![1, 2],
        vec![1, 2, 2],
        vec![1, 2, 4],
        vec![1, 2, 3, 4],
    ] {
        assert!(session.stage_league_ranking(7, invalid).is_err());
    }
    assert!(!session.has_pending_changes());
    session.stage_league_movement(7, 3).unwrap();
    session.stage_league_ranking(7, vec![3, 2, 1]).unwrap();
    let cal = session.competition_calendar(7, None, false, 0).unwrap();
    assert!(cal.ranking_pending && cal.movement.unwrap().pending);
    assert_eq!(cal.ranking, [3, 2, 1]);
    let effects = session.league_impacts().unwrap();
    assert_eq!(effects.len(), 2);
    assert_eq!(effects[0].ranking, [vec![1, 2, 3], vec![3, 2, 1]]);
    session.undo_club_field(-7, "league_ranking", None).unwrap();
    assert_eq!(session.club_changes().len(), 1);
    session.discard();
    session.stage_league_ranking(7, vec![2, 1, 3]).unwrap();
    session.stage_league_ranking(7, vec![3, 1, 2]).unwrap();
    assert!(session.export(&source).is_err());
    assert_eq!(session.club_changes().len(), 1);
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    bytes[rank..rank + 3].copy_from_slice(&[3, 1, 2]);
    assert_eq!(fs::read(&copy).unwrap(), bytes);
    let mut reopened = Session::open(&copy).unwrap();
    let cal = reopened.competition_calendar(7, None, false, 0).unwrap();
    assert_eq!(cal.ranking, [3, 1, 2]);
    assert!(!cal.ranking_pending && cal.movement.is_some());
    let altered = dir.0.join("malformed.sav");
    for rules in [[1, 1, 2, 0], [4, 1, 2, 0], [1, 2, 3, 9], [1, 4, 2, 5]] {
        bytes[rank..rank + 4].copy_from_slice(&rules);
        fs::write(&altered, &bytes).unwrap();
        let mut broken = Session::open(&altered).unwrap();
        assert!(broken.stage_league_ranking(7, vec![2, 1]).is_err());
        assert!(
            broken
                .competition_calendar(7, None, false, 0)
                .unwrap()
                .ranking
                .is_empty()
        );
    }
    bytes[rank..rank + 4].copy_from_slice(&[1, 2, 4, 5]);
    fs::write(&altered, &bytes).unwrap();
    let mut partial = Session::open(&altered).unwrap();
    assert!(partial.stage_league_ranking(7, vec![2, 1, 4]).is_err());
    partial.stage_league_ranking(7, vec![2, 1]).unwrap();
    let linked = dir.0.join("linked.sav");
    partial.export(&linked).unwrap();
    bytes.swap(rank, rank + 1);
    assert_eq!(fs::read(linked).unwrap(), bytes);
    partial.stage_league_ranking(7, vec![1, 2]).unwrap();
    assert!(!partial.has_pending_changes());
}

#[test]
fn uefa_pre_draw_swap_keeps_reserved_places_and_both_club_links() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, block)| (name, &base[block.offset as usize..][..block.size as usize]))
        .collect();
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2001 << 16) + 194);
    put_text(&mut general, 2004, b"3.9.68");
    let mut comps = vec![0; 329 * 107];
    for id in 0..329 {
        put32(&mut comps, id * 107, id as i32);
    }
    put_text(&mut comps, 328 * 107 + 4, b"UEFA Cup");
    let name = "UEFA Cup_328.tmp";
    let mut cup = vec![0; 25741];
    put_text(&mut cup, 0, name.as_bytes());
    let state = 15472;
    let entries = state + 884;
    let byes = state + 9399;
    for (offset, value) in [
        (80, 1),
        (84, 118),
        (88, 118),
        (state + 23, 8 + (145 << 16)),
        (state + 27, 2001),
        (state + 48, 328),
        (state + 52, 207),
        (byes - 4, 145 + (35 << 16)),
    ] {
        put32(&mut cup, offset, value);
    }
    let mut clubs = vec![0; 581 * 118];
    for (i, row) in clubs.chunks_exact_mut(581).enumerate() {
        let id = i as i32;
        put32(row, 0, id);
        put_text(row, 4, format!("Club {i}").as_bytes());
        put32(
            row,
            83,
            match id {
                0 | 1 | 82 | 83 => 61,
                2 | 84 => 74,
                _ => id + 100,
            },
        );
        put32(row, 475, 328);
        row[479] = if i < 83 { 2 } else { 1 };
        put32(&mut cup, 92 + i * 118, id);
        put32(&mut cup, entries + i * 6, id);
        cup[entries + i * 6 + 4] = row[479];
        if i >= 83 {
            let slot = byes + (i - 83) * 6;
            put32(&mut cup, slot, id);
            cup[slot + 4] = 3;
        }
    }
    for i in 118..145 {
        put32(&mut cup, entries + i * 6, -1);
    }
    let mut fixtures = [0; 83];
    put32(&mut fixtures, 0, 1);
    put32(&mut fixtures, 4, 7);
    put32(&mut fixtures, 48, 2001);
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general),
        ("club_comp.dat", &comps),
        (name, &cup),
        ("fixtures_2001.tmp", &fixtures),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let index = Index::open(&source).unwrap();
    let c = index.block(name).unwrap().offset as usize;
    let f = index.block("fixtures_2001.tmp").unwrap().offset as usize;
    let team = index.block("club.dat").unwrap().offset as usize;
    let mut session = Session::open(&source).unwrap();
    let allocation = |session: &mut Session| {
        let calendar = session.competition_calendar(328, None, false, 0).unwrap();
        let row = calendar
            .allocations
            .iter()
            .find(|row| row.country == "#61")
            .unwrap();
        assert_eq!(row.seeded, None);
        assert_eq!((row.direct, row.qualifying, row.unconfirmed), (1, 2, 1));
    };
    allocation(&mut session);
    for (comp, a, b) in [
        (328, 83, 82),
        (328, 83, 2),
        (328, 83, 83),
        (326, 83, 1),
        (328, 1, 83),
    ] {
        assert!(session.stage_qualification_swap(comp, a, b).is_err());
    }
    session.stage_qualification_swap(328, 83, 1).unwrap();
    allocation(&mut session);
    assert!(session.stage_qualification_swap(328, 83, 0).is_err());
    session.stage_qualification_swap(328, 84, 2).unwrap();
    assert_eq!(session.club_changes().len(), 2);
    session
        .undo_club_field(-328, "qualification_84", None)
        .unwrap();
    assert_eq!(session.club_changes().len(), 1);
    assert!(session.export(&source).is_err());
    session.export(&copy).unwrap();
    let mut expected = bytes.clone();
    put32(&mut expected, c + entries + 6, 83);
    put32(&mut expected, c + entries + 83 * 6, 1);
    put32(&mut expected, c + byes, 1);
    expected[team + 581 + 479] = 1;
    expected[team + 83 * 581 + 479] = 2;
    assert_eq!(fs::read(&copy).unwrap(), expected);
    let mut reopened = Session::open(&copy).unwrap();
    reopened.stage_qualification_swap(328, 1, 83).unwrap();
    reopened.discard();
    assert!(!reopened.has_pending_changes());
    assert_eq!(fs::read(source).unwrap(), bytes);
    let check_repair = |valid: &[u8], slot: usize| {
        let dir = FixtureDir::new();
        let path = dir.0.join("missing.sav");
        let repaired = dir.0.join("repaired.sav");
        let mut missing = valid.to_vec();
        put32(&mut missing, slot, -1);
        fs::write(&path, &missing).unwrap();
        let mut test = Session::open(&path).unwrap();
        let candidate = |s: &mut Session| {
            s.competition_calendar(328, None, false, 0)
                .unwrap()
                .uefa_repair
                .map(|(c, p)| (c.id, p))
        };
        assert_eq!(candidate(&mut test), Some((83, false)));
        assert!(test.stage_uefa_repair(328, 84).is_err());
        assert!(test.stage_uefa_repair(327, 83).is_err());
        assert!(test.stage_qualification_swap(328, 83, 1).is_err());
        let before = test.player(121).unwrap().abilities;
        test.stage(121, Abilities { ca: 153, ..before }).unwrap();
        test.stage_uefa_repair(328, 83).unwrap();
        assert_eq!(candidate(&mut test), Some((83, true)));
        assert!(test.export(&path).is_err());
        assert_eq!(test.club_changes()[0].field, "qualification_repair");
        test.undo_club_field(-328, "qualification_repair", None)
            .unwrap();
        assert!(test.has_pending_changes());
        assert_eq!(candidate(&mut test), Some((83, false)));
        test.stage(121, before).unwrap();
        assert!(!test.has_pending_changes());
        test.stage_uefa_repair(328, 83).unwrap();
        test.export(&repaired).unwrap();
        assert_eq!(fs::read(&path).unwrap(), missing);
        assert_eq!(fs::read(&repaired).unwrap(), valid);
        let mut reopened = Session::open(&repaired).unwrap();
        assert_eq!(candidate(&mut reopened), None);
        reopened.stage_qualification_swap(328, 83, 1).unwrap();
        for (pos, value) in [(slot + 6, -1), (slot + 4, 0), (slot, 84), (slot + 6, 83)] {
            let mut invalid = missing.clone();
            put32(&mut invalid, pos, value);
            let bad = dir.0.join("bad.sav");
            fs::write(&bad, invalid).unwrap();
            assert!(
                Session::open(&bad)
                    .unwrap()
                    .stage_uefa_repair(328, 83)
                    .is_err()
            );
        }
    };
    let check_main_entry = |valid: &[u8], entries: usize| {
        let dir = FixtureDir::new();
        let path = dir.0.join("missing.sav");
        for (slot, permitted) in [(1, true), (82, false), (83, true), (117, true)] {
            let mut missing = valid.to_vec();
            put32(&mut missing, entries + slot * 6, -1);
            fs::write(&path, &missing).unwrap();
            let mut save = Session::open(&path).unwrap();
            if !permitted {
                assert!(save.stage_uefa_repair(328, slot as i32).is_err());
                continue;
            }
            let repair = save
                .competition_calendar(328, None, false, 0)
                .unwrap()
                .uefa_repair
                .unwrap()
                .0;
            assert_eq!(repair.id, slot as i32);
            assert_eq!(
                repair.detail.as_deref(),
                Some(if slot < 82 { "qualifying" } else { "direct" })
            );
            save.stage_uefa_repair(328, repair.id).unwrap();
            let dest = dir.0.join(match slot {
                1 => "test.sav",
                83 => "copy.sav",
                _ => "repaired.sav",
            });
            save.export(&dest).unwrap();
            assert_eq!(fs::read(dest).unwrap(), valid);
        }
    };
    check_main_entry(&bytes, c + entries);
    check_repair(&bytes, c + byes);
    for (pos, value) in [
        (c + entries + 12, -1),
        (c + byes, -1),
        (c + entries + 118 * 6, 1),
        (c + entries + 6 + 4, 1),
        (team + 581 + 479, 1),
        (f + 4, 328),
    ] {
        let mut invalid = bytes.clone();
        put32(&mut invalid, c + entries + 6, -1);
        put32(&mut invalid, pos, value);
        let path = dir.0.join("malformed.sav");
        fs::write(&path, invalid).unwrap();
        let mut save = Session::open(&path).unwrap();
        assert!(save.stage_uefa_repair(328, 1).is_err());
        assert!(!save.has_pending_changes());
    }
    // Keep entry changes independent of the 51 national place counts.
    assert!(session.stage_uefa_quota(328, 61, 74).is_err());
    {
        let dir = FixtureDir::new();
        let path = dir.0.join("test.sav");
        let dest = dir.0.join("copy.sav");
        let mut seed = [0u8; 1522];
        seed[0] = 51;
        seed[919..921].copy_from_slice(&2001u16.to_le_bytes());
        for i in 0..51 {
            put32(&mut seed, 1 + i * 18, i as i32);
            seed[14 + i * 18] = match i {
                0 => 0,
                1 => 4,
                2..=16 => 3,
                _ => 2,
            };
        }
        let mut roster = clubs.clone();
        for (i, row) in roster.chunks_exact_mut(581).enumerate() {
            let nation = if i < 83 {
                i % 34
            } else if i == 83 {
                1
            } else {
                34 + (i - 84) % 17
            };
            put32(row, 83, nation as i32);
        }
        let mut data = blocks
            .iter()
            .copied()
            .filter(|(k, _)| *k != "club.dat")
            .collect::<Vec<_>>();
        data.extend([("club.dat", &roster[..]), ("uefa_seeding.tmp", &seed[..])]);
        let mut expected = container(&data);
        fs::write(&path, &expected).unwrap();
        let mut test = Session::open(&path).unwrap();
        for (comp, donor, recipient) in [
            (328, 1, 1),
            (328, 0, 3),
            (328, 3, 1),
            (328, 3, 90),
            (326, 1, 3),
        ] {
            assert!(test.stage_uefa_quota(comp, donor, recipient).is_err());
            assert!(!test.has_pending_changes());
        }
        test.stage_qualification_swap(328, 83, 1).unwrap();
        test.stage_uefa_quota(328, 1, 2).unwrap();
        assert!(test.stage_uefa_quota(328, 3, 2).is_err());
        assert_eq!(test.club_changes().len(), 2);
        test.undo_club_field(-328, "qualification_quota", None)
            .unwrap();
        assert_eq!(test.club_changes().len(), 1);
        test.undo_club_field(-328, "qualification_83", None)
            .unwrap();
        test.stage_uefa_quota(328, 1, 2).unwrap();
        test.stage_uefa_quota(328, 2, 1).unwrap();
        assert!(!test.has_pending_changes());
        test.stage_uefa_quota(328, 1, 2).unwrap();
        test.stage_uefa_quota(328, 1, 3).unwrap();
        assert_eq!(test.club_changes().len(), 1);
        let allocations = test
            .competition_calendar(328, None, false, 0)
            .unwrap()
            .allocations;
        assert_eq!(allocations.iter().filter_map(|r| r.seeded).sum::<u8>(), 117);
        assert_eq!(
            allocations.iter().find(|r| r.nation == 1).unwrap().seeded,
            Some(2)
        );
        test.export(&dest).unwrap();
        assert_eq!(fs::read(&path).unwrap(), expected);
        let off = Index::open(&path)
            .unwrap()
            .block("uefa_seeding.tmp")
            .unwrap()
            .offset as usize
            + 14;
        expected[off + 18] = 2;
        expected[off + 36] = 4;
        expected[off + 54] = 4;
        assert_eq!(fs::read(&dest).unwrap(), expected);
        let mut reread = Session::open(&dest).unwrap();
        reread.stage_uefa_quota(328, 2, 1).unwrap();
        reread.discard();
        assert!(!reread.has_pending_changes());
    }
    // The 2002 cup coexists with a 2001 archive under another language.
    for (stats, size, header) in [(116, 29565, 116), (117, 29683, 118)] {
        let dir = FixtureDir::new();
        let next = dir.0.join("localized.sav");
        let output = dir.0.join("copy.sav");
        let mut current = vec![0u8; size];
        let current_name = "Cup_328.tmp";
        put_text(&mut current, 0, current_name.as_bytes());
        put32(&mut current, 80, 1);
        put32(&mut current, 84, header);
        put32(&mut current, 88, stats);
        for (row, id) in (1..118).filter(|id| stats == 117 || *id != 8).enumerate() {
            put32(&mut current, 92 + 118 * row, id);
        }
        let start = size - 10269;
        current[start..].copy_from_slice(&cup[state..]);
        put32(&mut current, start + 27, 2002);
        put32(&mut current, start + 52, 206);
        let mut today = general;
        put32(&mut today, 3944, (2002 << 16) | 173);
        let mut archive_games = fixtures;
        put32(&mut archive_games, 4, 328);
        put32(&mut archive_games, 44, 2001 | (240 << 16));
        let mut data = blocks
            .iter()
            .copied()
            .filter(|(k, _)| !matches!(*k, "general.dat" | "fixtures_2001.tmp"))
            .collect::<Vec<_>>();
        data.extend([
            ("general.dat", &today[..]),
            (current_name, &current[..]),
            ("fixtures_2001.tmp", &archive_games[..]),
            ("fixtures_2002.tmp", &[0u8; 4][..]),
        ]);
        let mut expected = container(&data);
        fs::write(&next, &expected).unwrap();
        let mut second = Session::open(&next).unwrap();
        assert_eq!(
            second
                .competition_calendar(328, None, false, 0)
                .unwrap()
                .qualification_season,
            Some(2002)
        );
        assert!(second.stage_qualification_swap(328, 83, 0).is_err());
        second.stage_qualification_swap(328, 83, 1).unwrap();
        second.export(&output).unwrap();
        let idx = Index::open(&next).unwrap();
        let current_base = idx.block(current_name).unwrap().offset as usize + start;
        let club_start = idx.block("club.dat").unwrap().offset as usize;
        check_main_entry(&expected, current_base + 884);
        check_repair(&expected, current_base + 9399);
        for slot in [0, 8] {
            if stats == 117 && slot == 8 {
                continue;
            }
            let mut missing = expected.clone();
            put32(&mut missing, current_base + 884 + slot * 6, -1);
            let path = dir.0.join("missing.sav");
            fs::write(&path, missing).unwrap();
            let mut save = Session::open(&path).unwrap();
            assert!(save.stage_uefa_repair(328, slot as i32).is_err());
        }
        put32(&mut expected, current_base + 884 + 6, 83);
        put32(&mut expected, current_base + 884 + 83 * 6, 1);
        put32(&mut expected, current_base + 9399, 1);
        expected[club_start + 581 + 479] = 1;
        expected[club_start + 581 * 83 + 479] = 2;
        assert_eq!(fs::read(&output).unwrap(), expected);
        Session::open(&output)
            .unwrap()
            .stage_qualification_swap(328, 1, 83)
            .unwrap();
    }
    for (pos, value) in [
        (c + byes, 84),
        (c + entries + 118 * 6, 23),
        (c + state + 29, 1),
        (team + 581 + 479, 1),
        (f + 4, 328),
        (c + 92 + 118, 0),
    ] {
        let bad = dir.0.join("malformed.sav");
        let mut invalid = bytes.clone();
        put32(&mut invalid, pos, value);
        fs::write(&bad, invalid).unwrap();
        let mut broken = Session::open(&bad).unwrap();
        assert!(broken.stage_qualification_swap(328, 83, 1).is_err());
        assert!(!broken.has_pending_changes());
    }
}

#[test]
fn state_vacancies_require_all_historical_members_and_repair_only_missing_links() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "club.dat")
        .map(|(name, b)| (name, &base[b.offset as usize..][..b.size as usize]))
        .collect();
    let mut clubs = vec![0; 581 * 25];
    for (i, row) in clubs.chunks_exact_mut(581).enumerate() {
        put32(row, 0, i as i32);
        put_text(row, 4, format!("Club {i}").as_bytes());
        put32(row, 83, 27);
        put32(row, 87, -1);
        put32(
            row,
            96,
            match i {
                0 | 12 | 24 => -1,
                1..=11 => 262,
                _ => 266,
            },
        );
    }
    let mut general = [0; 3952];
    put32(&mut general, 3944, (2027 << 16) | 340);
    put_text(&mut general, 2004, b"26/27 V1.1");
    let mut comps = vec![0; 267 * 107];
    for i in 0..267 {
        put32(&mut comps, 107 * i, i as i32);
    }
    let mut honours = [0; 52];
    let mut games = vec![0; 4 + 12 * 79];
    put32(&mut games, 0, 12);
    let state = 92 + 12 * 118 + 1456;
    let mut leagues = [vec![0; state + 59], vec![0; state + 59]];
    let names = [
        "Campeonato Mineiro_262.tmp",
        "Campeonato Paranaense_266.tmp",
    ];
    for (side, id) in [262, 266].into_iter().enumerate() {
        let start = 12 * side;
        let league = &mut leagues[side];
        put_text(
            &mut comps,
            id * 107 + 4,
            names[side].split('_').next().unwrap().as_bytes(),
        );
        put32(&mut comps, id * 107 + 93, 27);
        put_text(league, 0, names[side].as_bytes());
        for (offset, value) in [
            (80, 1),
            (84, 12),
            (88, 12),
            (state + 49, 2027),
            (state + 55, id as i32),
        ] {
            put32(league, offset, value);
        }
        for j in 0..12 {
            put32(league, 92 + j * 118, (start + j) as i32);
        }
        let record = &mut honours[26 * side..];
        put32(record, 0, side as i32);
        put32(record, 4, id as i32);
        put32(record, 8, 2027);
        put32(record, 10, start as i32);
        for j in 0..6 {
            let game = &mut games[4 + 79 * (side * 6 + j)..];
            for (offset, value) in [
                (0, id as i32),
                (12, (start + j * 2) as i32),
                (16, (start + j * 2 + 1) as i32),
                (40, 2027),
                (44, 2027),
            ] {
                put32(game, offset, value);
            }
        }
    }
    blocks.extend([
        ("club.dat", &clubs[..]),
        ("general.dat", &general[..]),
        ("club_comp.dat", &comps[..]),
        ("club_comp_history.dat", &honours[..]),
        ("fixtures_2027.tmp", &games[..]),
        (names[0], &leagues[0][..]),
        (names[1], &leagues[1][..]),
    ]);
    let bytes = container(&blocks);
    fs::write(&source, &bytes).unwrap();
    let mut save = Session::open(&source).unwrap();
    let sizes = |s: &mut Session| {
        s.competition_calendar(262, None, false, 0)
            .unwrap()
            .state_entries
            .unwrap()
            .map(|r| r.len())
    };
    assert_eq!(sizes(&mut save), [11, 11, 2]);
    assert!(save.stage_club_state_swap(1, 13).is_err());
    let full = [(0..12).collect::<Vec<_>>(), (12..24).collect::<Vec<_>>()];
    let mut outsider = full.clone();
    outsider[0][0] = 24;
    assert!(save.stage_state_entries(262, outsider).is_err());
    assert!(!save.has_pending_changes());
    save.stage_state_entries(266, full.clone()).unwrap();
    assert_eq!(sizes(&mut save), [12, 12, 0]);
    let changes = save.club_changes();
    assert_eq!(changes.len(), 2);
    assert!(changes.iter().all(|e| e.before == "—"));
    save.undo_club_field(12, "state_swap", None).unwrap();
    assert_eq!(sizes(&mut save), [11, 11, 2]);
    save.stage_state_entries(262, full).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), bytes);
    let start = Index::open(&source)
        .unwrap()
        .block("club.dat")
        .unwrap()
        .offset as usize;
    let mut expected = bytes.clone();
    put32(&mut expected, start + 96, 262);
    put32(&mut expected, start + 12 * 581 + 96, 266);
    assert_eq!(fs::read(&copy).unwrap(), expected);
    assert_eq!(sizes(&mut Session::open(&copy).unwrap()), [12, 12, 0]);
    for (i, other) in [(0, 99), (24, 262)] {
        let path = dir.0.join("malformed.sav");
        let mut bad = bytes.clone();
        put32(&mut bad, start + 581 * i + 96, other);
        fs::write(&path, bad).unwrap();
        let mut broken = Session::open(&path).unwrap();
        assert!(
            broken
                .competition_calendar(262, None, false, 0)
                .unwrap()
                .state_entries
                .is_none()
        );
    }
}

fn completed_english_tiers() -> (Vec<u8>, Vec<usize>) {
    let mut bytes = english_tiers(10);
    let index = Index::read(Cursor::new(&bytes), bytes.len() as u64).unwrap();
    let offset = |name: &str| index.block(name).unwrap().offset as usize;
    put32(&mut bytes, offset("general.dat") + 3944, (2002 << 16) + 154);
    let mut flags = vec![];
    let divisions = [
        ("English Premier Division_7.tmp", 20),
        ("English First Division_8.tmp", 24),
        ("English Second Division_9.tmp", 24),
        ("English Third Division_10.tmp", 24),
    ];
    for (tier, (name, n)) in divisions.into_iter().enumerate() {
        let state = offset(name) + 92 + n * 118 + 16 + 1440;
        for i in 0..n {
            let row = state + 130 * n - 34 + 59 * i;
            for (side, games) in [(17, 2 * (n - 1)), (31, n - 1), (45, n - 1)] {
                bytes[row + side] = games as u8;
                bytes[row + side + 2] = games as u8;
                bytes[row + side + 8] = games as u8;
            }
            let flag = match (tier, i) {
                (_, 0) => 5,
                (3, 1 | 2 | 4) | (1 | 2, 1 | 3) => 0,
                (3, 3 | 5 | 6) | (1 | 2, 2 | 4 | 5) => 254,
                _ if i >= n - [3, 3, 4, 1][tier] => 3,
                _ => 255,
            };
            flags.push(row + 55);
            bytes[row + 55..row + 59].copy_from_slice(&[flag, 0, i as u8 + 1, i as u8 + 1]);
        }
    }
    let start = offset("fixtures_2001.tmp");
    let mut calendar = bytes[start..start + 4 + 2036 * 79].to_vec();
    for game in calendar[4..].chunks_exact_mut(79) {
        game[66] = 255;
        game[67..71].fill(0);
    }
    put32(&mut calendar, 0, 2051);
    for (division, shift) in [(8, 0), (9, 24), (10, 49)] {
        for (home, away, stage) in [
            (25, 22, 133),
            (23, 24, 133),
            (22, 25, 134),
            (24, 23, 134),
            (23, 25, 150),
        ] {
            let mut game = [0; 79];
            put32(&mut game, 0, division);
            put32(&mut game, 12, home + shift);
            put32(&mut game, 16, away + shift);
            let day = match stage {
                133 => 320,
                134 => 325,
                _ => 330,
            };
            put32(&mut game, 40, 2001 + (day << 16));
            put32(&mut game, 44, 2001);
            game[48] = stage;
            game[50] = 160;
            game[52] = u8::from(stage == 150);
            game[67] = if stage == 133 { 2 } else { 1 };
            game[71..75].fill(255);
            calendar.extend(game);
        }
    }
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| *name != "fixtures_2001.tmp")
        .map(|(name, b)| (name, &bytes[b.offset as usize..][..b.size as usize]))
        .collect();
    blocks.push(("fixtures_2001.tmp", &calendar));
    let input = container(&blocks);
    let rebuilt = Index::read(Cursor::new(&input), input.len() as u64).unwrap();
    for (i, flag) in flags.iter_mut().enumerate() {
        let name = divisions[if i < 20 { 0 } else { 1 + (i - 20) / 24 }].0;
        *flag = *flag - offset(name) + rebuilt.block(name).unwrap().offset as usize;
    }
    (input, flags)
}

#[test]
fn english_lower_divisions_only_export_standard_direct_places() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    fs::write(&source, english_tiers(10)).unwrap();
    for (upper, standard, proposed) in [(8, 2, 3), (9, 3, 2)] {
        let mut save = Session::open(&source).unwrap();
        let rule = save
            .competition_calendar(upper, None, false, 0)
            .unwrap()
            .movement
            .unwrap();
        assert_eq!(rule.restore_only, Some(standard));
        save.stage_league_movement(upper, proposed).unwrap();
        assert!(save.export(&copy).is_err());
        assert!(!copy.exists());
        assert!(save.has_pending_changes());
    }
}

#[test]
fn english_rollover_preserves_adjacent_pairs_on_undo() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let (mut bytes, flags) = completed_english_tiers();
    fs::write(&source, &bytes).unwrap();
    let mut save = Session::open(&source).unwrap();
    save.stage_extra_promotion(22, 16).unwrap();
    save.stage_extra_promotion(46, 40).unwrap();
    save.stage_extra_promotion(71, 63).unwrap();
    save.undo_club_field(-8, "extra_promotion", None).unwrap();
    assert_eq!(save.club_changes().len(), 2);
    for id in 7..=9 {
        assert_eq!(
            save.competition_calendar(id, None, false, 0)
                .unwrap()
                .extra_promotion_pending,
            id != 8
        );
    }
    save.stage_extra_promotion(46, 40).unwrap();
    save.export(&copy).unwrap();
    for (up, down) in [(22, 16), (46, 40), (71, 63)] {
        bytes[flags[up]] = 0;
        bytes[flags[down]] = 3;
    }
    assert_eq!(fs::read(copy).unwrap(), bytes);
}

#[test]
fn fourth_promotion_requires_completed_playoffs_and_updates_both_flags_atomically() {
    let dir = FixtureDir::new();
    let source = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let (input, flags) = completed_english_tiers();
    let rebuilt = Index::read(Cursor::new(&input), input.len() as u64).unwrap();
    fs::write(&source, &input).unwrap();
    let mut save = Session::open(&source).unwrap();
    let calendar = save.competition_calendar(7, None, false, 0).unwrap();
    assert!(calendar.final_standings);
    assert_eq!(calendar.standings.len(), 20);
    assert!(calendar.extra_promotion.is_some());
    assert!(calendar.movement.is_none());
    assert!(save.stage_points_deduction(7, 0, 4).is_err());
    assert!(save.stage_league_ranking(7, vec![2, 1, 3]).is_err());
    assert!(save.stage_extra_promotion(23, 16).is_err());
    assert!(save.stage_extra_promotion(22, 19).is_err());
    save.stage_extra_promotion(22, 16).unwrap();
    assert!(save.export(&source).is_err());
    assert_eq!(save.club_changes().len(), 1);
    save.undo_club_field(-7, "extra_promotion", None).unwrap();
    assert!(!save.has_pending_changes());
    save.stage_extra_promotion(22, 16).unwrap();
    save.export(&copy).unwrap();
    assert_eq!(fs::read(&source).unwrap(), input);
    let mut expected = input.clone();
    expected[flags[16]] = 3;
    expected[flags[22]] = 0;
    assert_eq!(fs::read(&copy).unwrap(), expected);
    assert!(
        Session::open(&copy)
            .unwrap()
            .stage_extra_promotion(22, 16)
            .is_err()
    );
    let source = dir.0.join("malformed.sav");
    let last = rebuilt.block("fixtures_2001.tmp").unwrap().offset as usize + 4 + 2040 * 79;
    for (pos, value) in [
        (flags[23], 254),
        (flags[22], 0),
        (last + 67, 0),
        (last + 16, 24),
        (last + 48, 134),
        (last - 79 + 68, 255),
        (last - 79 + 67, 3),  // A losing semifinalist cannot play the final.
        (last - 79 + 67, 2),  // Tied aggregate without a decider.
        (last - 79 + 42, 75), // Return leg after the final.
    ] {
        let mut bad = input.clone();
        bad[pos] = value;
        fs::write(&source, bad).unwrap();
        assert!(
            Session::open(&source)
                .unwrap()
                .stage_extra_promotion(22, 16)
                .is_err(),
            "{pos}"
        );
    }
    // Club 23 wins the first leg 2–0. A 2–0 return needs extra time,
    // then penalties if the aggregate is still level.
    let second = last - 79;
    for (scores, eligible) in [
        ([2, 1, 255, 255], true),
        ([3, 0, 255, 255], false),
        ([2, 0, 4, 5], true),
        ([2, 0, 5, 4], false),
        ([2, 0, 4, 4], false),
        ([255, 255, 4, 5], false),
    ] {
        let mut tie = input.clone();
        tie[second + 67] = 2;
        tie[second + 71..second + 75].copy_from_slice(&scores);
        fs::write(&source, tie).unwrap();
        let mut save = Session::open(&source).unwrap();
        assert_eq!(
            save.stage_extra_promotion(22, 16).is_ok(),
            eligible,
            "{scores:?}"
        );
    }
    // The old header edit marked four relegations but supplied only three promotions.
    let mut repair = input;
    let top = rebuilt
        .block("English Premier Division_7.tmp")
        .unwrap()
        .offset as usize
        + 92
        + 20 * 118
        + 16
        + 1440;
    let bottom = rebuilt
        .block("English First Division_8.tmp")
        .unwrap()
        .offset as usize
        + 92
        + 24 * 118
        + 16
        + 1440;
    repair[top + 71] = 4;
    repair[bottom + 68] = 3;
    repair[flags[16]] = 3;
    repair[flags[26]] = 1;
    fs::write(&source, &repair).unwrap();
    let mut save = Session::open(&source).unwrap();
    assert!(save.stage_extra_promotion(22, 16).is_err());
    save.stage_extra_promotion(22, 19).unwrap();
    let restored = dir.0.join("linked.sav");
    save.export(&restored).unwrap();
    assert_eq!(fs::read(source).unwrap(), repair);
    repair[flags[22]] = 0;
    assert_eq!(fs::read(restored).unwrap(), repair);
}

#[test]
fn preference_integrity_distinguishes_missing_invalid_duplicate_and_shared_links() {
    use cm_save::PreferenceIssue::*;
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let check = |ids: [i32; 2], prefs: &[u8]| {
        let mut source = base.clone();
        let staff = index.block("staff.dat").unwrap().offset as usize;
        put32(&mut source, staff + 110, 1);
        put32(&mut source, staff + 220, 2);
        put32(&mut source, staff + 101, ids[0]);
        put32(&mut source, staff + 211, ids[1]);
        put32(&mut source, staff + 321, -1);
        let mut blocks: Vec<_> = index
            .blocks()
            .map(|(name, b)| {
                (
                    name,
                    &source[b.offset as usize..(b.offset + b.size) as usize],
                )
            })
            .collect();
        blocks.push(("Preferences.dat", prefs));
        let bytes = container(&blocks);
        fs::write(&path, &bytes).unwrap();
        let session = Session::open(&path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), bytes);
        session
    };
    let mut rows = [255; 104];
    put32(&mut rows, 0, 1);
    put32(&mut rows, 52, 2);
    let session = check([-1, 3], &rows);
    let first = session.preference_integrity("joao", 0, 1).unwrap();
    assert_eq!(first.total, 1);
    assert_eq!(first.items[0].player, Some(121));
    assert_eq!(first.items[0].issue, Missing);
    let second = session.preference_integrity("", 1, 1).unwrap();
    assert_eq!(second.total, 2);
    assert_eq!(second.items[0].issue, Unknown);
    drop(session);
    assert_eq!(
        check([1, 2], &rows)
            .preference_integrity("", 0, 2)
            .unwrap()
            .total,
        0
    );
    assert_eq!(
        check([1, 1], &rows)
            .preference_integrity("", 0, 2)
            .unwrap()
            .items[0]
            .issue,
        Shared
    );
    put32(&mut rows, 52, 1);
    assert_eq!(
        check([1, 2], &rows)
            .preference_integrity("", 0, 2)
            .unwrap()
            .items[0]
            .issue,
        Duplicate
    );
    assert!(
        check([1, 2], &rows[..51])
            .preference_integrity("", 0, 2)
            .is_none()
    );
}

#[test]
fn creates_a_private_preference_only_for_validated_missing_links() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let mut base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let staff = index.block("staff.dat").unwrap().offset as usize;
    for n in 0..3 {
        put32(&mut base, staff + 110 * n, n as i32);
        put32(
            &mut base,
            staff + 110 * n + 101,
            if n == 1 { 0 } else { -1 },
        );
    }
    let mut prefs = [255; 52];
    put32(&mut prefs, 0, 0);
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"26/27 V1.1");
    let pack = |count: i32, general: &[u8]| {
        let mut db = [0; 1281];
        put_text(&mut db, 1214, b"Preferences.dat");
        put32(&mut db, 1265, 22);
        put32(&mut db, 1269, count);
        let mut blocks: Vec<_> = index
            .blocks()
            .map(|(name, b)| (name, &base[b.offset as usize..(b.offset + b.size) as usize]))
            .collect();
        blocks.extend([
            ("Preferences.dat", &prefs[..]),
            ("index.dat", &db),
            ("general.dat", general),
        ]);
        container(&blocks)
    };
    for invalid in [pack(2, &general), pack(1, &[0; 2024])] {
        fs::write(&path, invalid).unwrap();
        let session = Session::open(&path).unwrap();
        assert!(session.preferences(session.player(121).unwrap()).is_none());
    }
    let original = pack(1, &general);
    fs::write(&path, &original).unwrap();
    let mut session = Session::open(&path).unwrap();
    assert!(session.preference_integrity("", 0, 1).unwrap().items[0].can_create);
    let mut choices = [[None; 3]; 4];
    choices[0][0] = Some(88);
    let mut abilities = session.player(121).unwrap().abilities;
    abilities.ca = 145;
    stage_test_preferences(&mut session, choices, abilities).unwrap();
    session.undo_field(121, "preference:0:0").unwrap();
    assert_eq!(session.changed_players().count(), 1);
    assert!(
        session
            .preferences(session.player(121).unwrap())
            .unwrap()
            .pending
            .is_none()
    );
    stage_test_preferences(&mut session, choices, abilities).unwrap();
    assert!(session.export(&path).is_err());
    session.export(&copy).unwrap();
    assert_eq!(fs::read(&path).unwrap(), original);
    let reopened = Session::open(&copy).unwrap();
    let player = reopened.player(121).unwrap();
    assert_eq!(player.abilities.ca, 145);
    let info = reopened.preferences(player).unwrap();
    assert!(info.editable && !info.creating);
    assert_eq!(
        info.original.map(|row| row.map(|t| t.map(|v| v.id))),
        choices
    );
    assert_eq!(reopened.preference_integrity("", 0, 1).unwrap().total, 0);
    let output = fs::read(copy).unwrap();
    let idx = Index::read(Cursor::new(&output), output.len() as u64).unwrap();
    assert_eq!(idx.block("Preferences.dat").unwrap().size, 104);
    assert_eq!(
        &output[idx.block("index.dat").unwrap().offset as usize + 1269..][..4],
        &2i32.to_le_bytes()
    );
    assert_eq!(output.len(), original.len() + 52);
}

#[test]
fn preference_batch_skips_ambiguous_players_and_preserves_individual_edits() {
    let dir = FixtureDir::new();
    let path = dir.0.join("test.sav");
    let copy = dir.0.join("copy.sav");
    let base = fixture();
    let index = Index::read(Cursor::new(&base), base.len() as u64).unwrap();
    let source = |name| {
        let b = index.block(name).unwrap();
        &base[b.offset as usize..(b.offset + b.size) as usize]
    };
    let mut staff = source("staff.dat").to_vec();
    staff.resize(5 * 110, 0);
    for (i, id) in [121, 322, 910, 910, -1].into_iter().enumerate() {
        put32(&mut staff, 110 * i, i as i32);
        put32(&mut staff, 110 * i + 97, id);
        put32(&mut staff, 110 * i + 101, if i == 4 { 0 } else { -1 });
    }
    let mut players = source("player.dat").to_vec();
    players.resize(210, 0);
    put32(&mut players, 140, 910);
    let mut prefs = [255; 52];
    put32(&mut prefs, 0, 0);
    put32(&mut prefs, 4, 88);
    let mut general = [0; 2024];
    put_text(&mut general, 2004, b"26/27 V1.1");
    let mut db = [0; 1281];
    put_text(&mut db, 1214, b"Preferences.dat");
    put32(&mut db, 1265, 22);
    put32(&mut db, 1269, 1);
    let mut blocks: Vec<_> = index
        .blocks()
        .filter(|(name, _)| !matches!(*name, "staff.dat" | "player.dat"))
        .map(|(name, _)| (name, source(name)))
        .collect();
    blocks.extend([
        ("staff.dat", &staff[..]),
        ("player.dat", &players),
        ("Preferences.dat", &prefs),
        ("index.dat", &db),
        ("general.dat", &general),
    ]);
    let original = container(&blocks);
    fs::write(&path, &original).unwrap();
    let mut s = Session::open(&path).unwrap();
    assert_eq!(s.preference_integrity("", 0, 1).unwrap().total, 4);
    assert_eq!(s.preference_batch_candidates(), 2);
    assert_eq!(s.stage_preference_batch(), 2);
    assert_eq!(s.stage_preference_batch(), 2);
    assert!(s.has_pending_changes());
    assert_eq!(
        s.preference_integrity("", 0, 10)
            .unwrap()
            .items
            .iter()
            .filter(|r| r.in_batch)
            .count(),
        2
    );
    let mut choices = [[None; 3]; 4];
    choices[0][0] = Some(88);
    let mut abilities = s.player(121).unwrap().abilities;
    abilities.ca = 145;
    stage_test_preferences(&mut s, choices, abilities).unwrap();
    s.undo_preference_batch();
    assert!(s.has_pending_changes());
    assert!(
        s.preferences(s.player(121).unwrap())
            .unwrap()
            .pending
            .is_some()
    );
    assert_eq!(s.stage_preference_batch(), 1);
    s.discard();
    assert!(!s.has_pending_changes());
    assert_eq!(s.stage_preference_batch(), 2);
    stage_test_preferences(&mut s, choices, abilities).unwrap();
    assert!(s.export(&path).is_err());
    assert_eq!(s.preference_batch_size(), 2);
    s.export(&copy).unwrap();
    assert!(!s.has_pending_changes());
    assert_eq!(fs::read(&path).unwrap(), original);
    let out = Session::open(&copy).unwrap();
    assert_eq!(out.preference_batch_candidates(), 0);
    let remaining = out.preference_integrity("", 0, 10).unwrap();
    assert_eq!(remaining.total, 2);
    assert!(
        remaining
            .items
            .iter()
            .all(|r| r.player.is_none() && r.reference == -1)
    );
    let first = out.player(121).unwrap();
    assert_eq!(first.abilities.ca, 145);
    assert_eq!(
        out.preferences(first).unwrap().original[0][0]
            .as_ref()
            .unwrap()
            .id,
        88
    );
    let second = out.preferences(out.player(322).unwrap()).unwrap();
    assert!(
        second.editable
            && !second.creating
            && second.original.iter().flatten().all(Option::is_none)
    );
    let bytes = fs::read(copy).unwrap();
    let table = Index::read(Cursor::new(&bytes), bytes.len() as u64)
        .unwrap()
        .block("Preferences.dat")
        .unwrap();
    assert_eq!(table.size, 156);
    assert_eq!(&bytes[table.offset as usize..][..52], &prefs);
}
