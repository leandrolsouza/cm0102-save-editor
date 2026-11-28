use crate::{
    AttributeValue, Block, CallUp, CareerRow, CareerStats, Error, Index, NewLoanRequest,
    PreferenceIds, PreferenceTarget, Preferences, Result, TransferRequest,
    active_stats::{ACTIVE_FIRST, ACTIVE_LEAGUE, ActiveStats},
    attributes::{Attributes, FIELDS, GOALKEEPER},
    club_calendar::{archive_cutoff, argentine_archive_year, english_premier_division},
    contracts::{
        AcceptedOffers, CONTRACT_FLAGS_OFFSET, ContractRecord, ContractState, ContractTerms,
        Contracts, LINK_SIZE, LINK_START, LOAN_END_OFFSET, LoanContract, MAX_WAGE, PlannedLoan,
        PlayerContracts, ROLE_OFFSET, SHIRT_OFFSET, TERMS_OFFSET, TERMS_SIZE, TRANSFER_OFFSET,
        loan_record, read_contract_links, read_contracts,
    },
    date::Date,
    history::{History, LoanHistory, export_loan_history},
    i32_at, invalid, latin1,
    national::{CallUpChange, CallUpPlan, NationalTeams},
    open_source,
    preferences::{
        CLUB_MANAGER, EMPTY, Person, PreferenceRecord, RECORD_SIZE, RawPreferences,
        STAFF_REFERENCE, field_offset, is_club_list,
    },
    squad::{
        FITNESS_OFFSETS, FitnessRecord, INJURY_DAYS_OFFSET, MORALE_OFFSET, SquadState, read_fitness,
    },
    suspensions::{Suspension, SuspensionRecord, read_suspensions},
    transfers::{PlannedTransfer, ReleaseQueue, TransferBatch, TransferLayout},
    u32_at,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, hash_map::Entry},
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[path = "undo.rs"]
mod undo;

const CLUB_SIZE: usize = 581;
const CLUB_NATION_OFFSET: usize = 83;
const CLUB_DIVISION_OFFSET: usize = 87;
const CLUB_ROSTER_OFFSET: usize = 215;
const CLUB_ROSTER_SIZE: usize = 50;
const STAFF_SIZE: usize = 110;
const NAME_SIZE: usize = 60;
const PLAYER_SIZE: usize = 70;
const STAFF_CLUB_OFFSET: usize = 57;
const STAFF_SQUAD_OFFSET: usize = 94;
const STAFF_PLAYER_OFFSET: usize = 97;
const STAFF_EURO_REGISTRATION_OFFSET: usize = 109;
const CLUB_SQUAD_MASK: u8 = 3;
const CLUB_FIRST_TEAM: u8 = 1;
const PLAYER_ABILITIES_OFFSET: usize = 5;
const STAFF_NAME_OFFSETS: [usize; 3] = [4, 8, 12];
const NAME_BLOCKS: [&str; 3] = ["first_names.dat", "second_names.dat", "common_names.dat"];
const NAME_DESCRIPTORS: [u64; 3] = [142, 209, 276];
const NAME_COUNT_OFFSET: usize = 55;
const BIRTH_OFFSET: usize = 16;
const NATION_OFFSETS: [usize; 2] = [26, 30];
const INTERNATIONAL_OFFSET: usize = 34;
const NATION_SIZE: usize = 290;
const GAME_DATE_OFFSET: u64 = 3944;
const SAVED_VERSION_OFFSET: u64 = 2004;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Club {
    pub id: i32,
    pub name: String,
    search: String,
    manager: i32,
    indexed: bool,
    offset: u64,
    nation: i32,
    division: i32,
    inbound_loans: usize,
    roster: [i32; CLUB_ROSTER_SIZE],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abilities {
    pub ca: i16,
    pub pa: i16,
}

impl Abilities {
    fn decode(bytes: [u8; 4]) -> Self {
        Self {
            ca: i16::from_le_bytes([bytes[0], bytes[1]]),
            pa: i16::from_le_bytes([bytes[2], bytes[3]]),
        }
    }

    fn encode(self) -> [u8; 4] {
        let [c1, c2] = self.ca.to_le_bytes();
        let [p1, p2] = self.pa.to_le_bytes();
        [c1, c2, p1, p2]
    }
}

#[derive(Debug)]
pub struct Player {
    pub id: i32,
    pub name: String,
    pub club_id: Option<i32>,
    pub abilities: Abilities,
    pub editable: bool,
    offset: u64,
    staff_offset: u64,
    staff_id: i32,
    no_loan_link: bool,
    name_ids: [i32; 3],
    birth: [u8; 10],
    nations: [i32; 2],
    international: InternationalRecord,
    national_team: i32,
    national_job: u8,
    national_date: [u8; 8],
    squad_flags: u8,
    euro_registration: u8,
    attributes: Attributes,
    preference_id: i32,
    morale: u8,
    fitness: Option<FitnessRecord>,
    contracts: PlayerContracts,
    suspensions: Vec<SuspensionRecord>,
    search: String,
}

pub struct Page<T> {
    pub total: usize,
    pub items: Vec<T>,
}

pub struct Identity {
    pub birth_date: Option<String>,
    pub nationalities: [String; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InternationalRecord {
    pub caps: u8,
    pub goals: u8,
    pub primary_only: Option<bool>,
}

pub struct FutureTransfer<'a> {
    pub club_id: i32,
    pub club: &'a str,
    pub date: String,
    pub fee: i32,
    pub wage: Option<i32>,
    pub contract_end: Option<String>,
}

pub struct PendingLoan<'a> {
    pub club: &'a str,
    pub club_id: i32,
    pub end: String,
    pub wage_share: i32,
    pub allow_cup_matches: bool,
    pub allow_parent_matches: bool,
}

pub struct ProfileEdit<'a> {
    pub abilities: Abilities,
    pub names: [&'a str; 3],
    pub birth_date: &'a str,
    pub nationalities: [&'a str; 2],
    pub international: Option<InternationalRecord>,
    pub attributes: &'a [(&'a str, i32)],
    pub preferences: Option<PreferenceIds>,
    pub squad_state: Option<SquadState>,
    pub suspensions: Option<&'a [(u16, u16)]>,
    pub contract: Option<ContractTerms>,
    pub trial_end: Option<&'a str>,
    pub loan_end: Option<&'a str>,
    pub loan_recall: bool,
    pub new_loan: Option<NewLoanRequest<'a>>,
    pub release_compensation: Option<i32>,
    pub transfer: Option<TransferRequest<'a>>,
}

struct Country {
    id: i32,
    label: String,
    search: String,
    archive_year: Option<u16>,
    admits_foreign_loans: bool,
    english_loan_rules: bool,
    english_work_permits: bool,
    eu_nationality: bool,
    swiss_nationality: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct IdentityEdit {
    birth: [u8; 10],
    nations: [i32; 2],
}

#[derive(Clone, Copy)]
struct LoanEdit {
    end: Date,
    recall: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub player_id: i32,
    pub before: Abilities,
    pub after: Abilities,
}

#[derive(Clone, Copy)]
struct EnglishLoanRules {
    seasonal: u8,
    simultaneous: usize,
    restricted_division: Option<i32>,
}

pub struct Session {
    source: BufReader<File>,
    length: u64,
    clubs: Vec<Club>,
    club_lookup: HashMap<i32, usize>,
    players: Vec<Player>,
    player_lookup: HashMap<i32, usize>,
    edits: BTreeMap<i32, Abilities>,
    names: [NameTable; 3],
    name_growth: [Option<NameGrowth>; 3],
    name_edits: BTreeMap<i32, [Option<NameEdit>; 3]>,
    current_date: Option<Date>,
    countries: Vec<Country>,
    identity_edits: BTreeMap<i32, IdentityEdit>,
    international_edits: BTreeMap<i32, InternationalRecord>,
    national_teams: Option<NationalTeams>,
    call_up_edits: BTreeMap<i32, i32>,
    attribute_edits: BTreeMap<i32, BTreeMap<usize, i32>>,
    preferences: HashMap<i32, PreferenceRecord>,
    preference_edits: BTreeMap<i32, RawPreferences>,
    squad_edits: BTreeMap<i32, SquadState>,
    suspension_edits: BTreeMap<i32, BTreeMap<u16, u16>>,
    contract_edits: BTreeMap<i32, [u8; TERMS_SIZE]>,
    loan_edits: BTreeMap<i32, LoanEdit>,
    release_queue: Option<(ReleaseQueue, TransferLayout)>,
    english_loan_rules: Option<EnglishLoanRules>,
    release_edits: BTreeMap<i32, i32>,
    accepted_offers: Option<AcceptedOffers>,
    transfer_edits: BTreeMap<i32, PlannedTransfer>,
    new_loan_edits: BTreeMap<i32, PlannedLoan>,
    general_links: Option<u64>,
    history: Option<History>,
    active_stats: Option<ActiveStats>,
    history_edits: BTreeMap<i32, BTreeMap<u32, CareerStats>>,
    people: Vec<Person>,
    people_lookup: HashMap<i32, Option<usize>>,
}

struct NameTable {
    texts: Vec<String>,
    countries: Vec<i32>,
    indexed_rows: bool,
}

enum NameEdit {
    Reference(i32),
    New(String),
}

#[derive(Clone, Copy)]
struct NameGrowth {
    block: Block,
    entry_offset: u64,
    count_offset: u64,
}

pub(crate) struct Patch {
    offset: u64,
    before: Box<[u8]>,
    after: Box<[u8]>,
}

impl Patch {
    pub(crate) fn bytes<const N: usize>(offset: u64, before: [u8; N], after: [u8; N]) -> Self {
        Self {
            offset,
            before: Box::new(before),
            after: Box::new(after),
        }
    }

    pub(crate) fn number(offset: u64, before: u32, after: u32) -> Self {
        Self::bytes(offset, before.to_le_bytes(), after.to_le_bytes())
    }
}

impl Session {
    pub fn open(path: &Path) -> Result<Self> {
        let file = open_source(path)?;
        let length = file.metadata()?.len();
        let mut source = BufReader::new(file);
        let index = Index::read(&mut source, length)?;
        let current_date = read_current_date(&mut source, &index)?;
        let countries = read_countries(&mut source, &index, current_date)?;
        let english_loan_rules = read_english_loan_rules(&mut source, &index)?;
        let mut clubs = Vec::new();
        let mut club_ids = HashSet::new();
        let club_block = index.block("club.dat")?;
        visit_rows::<CLUB_SIZE>(&mut source, club_block, |offset, row| {
            let id = i32_at(row, 0);
            let name = latin1(&row[4..54]);
            let short = latin1(&row[56..82]);
            if !club_ids.insert(id) {
                return Err(invalid("O save contém clubes com o mesmo identificador."));
            }
            let search = fold_search(&format!("{name} {short}"));
            clubs.push(Club {
                id,
                name,
                search,
                manager: i32_at(row, CLUB_MANAGER),
                indexed: u64::try_from(id) == Ok((offset - club_block.offset) / CLUB_SIZE as u64),
                offset,
                nation: i32_at(row, CLUB_NATION_OFFSET),
                division: i32_at(row, CLUB_DIVISION_OFFSET),
                inbound_loans: 0,
                roster: std::array::from_fn(|index| i32_at(row, CLUB_ROSTER_OFFSET + 4 * index)),
            });
            Ok(())
        })?;
        clubs.sort_by(|a, b| a.search.cmp(&b.search).then(a.id.cmp(&b.id)));
        let club_lookup: HashMap<_, _> = clubs
            .iter()
            .enumerate()
            .map(|(i, club)| (club.id, i))
            .collect();
        let names = [
            read_names(&mut source, &index, NAME_BLOCKS[0])?,
            read_names(&mut source, &index, NAME_BLOCKS[1])?,
            read_names(&mut source, &index, NAME_BLOCKS[2])?,
        ];
        let mut name_growth = [None; 3];
        for (field, table) in names.iter().enumerate() {
            if table.indexed_rows {
                name_growth[field] = name_growth_for(&mut source, &index, field)?;
            }
        }

        let mut records = HashMap::new();
        let player_block = index.block("player.dat")?;
        let mut players_indexed = true;
        visit_rows::<PLAYER_SIZE>(&mut source, player_block, |offset, row| {
            players_indexed &= u64::try_from(i32_at(row, 0))
                == Ok((offset - player_block.offset) / PLAYER_SIZE as u64);
            let id = i32_at(row, 0);
            let offset = offset + PLAYER_ABILITIES_OFFSET as u64;
            let abilities = Abilities::decode(row[5..9].try_into().unwrap());
            let attributes: [u8; 60] = row[9..69].try_into().unwrap();
            if records
                .insert(
                    id,
                    (offset, abilities, attributes, row[MORALE_OFFSET as usize]),
                )
                .is_some()
            {
                return Err(invalid(
                    "O save contém jogadores com o mesmo identificador.",
                ));
            }
            Ok(())
        })?;
        let mut linked: HashMap<i32, Player> = HashMap::new();
        let mut preferences = read_preferences(&mut source, &index)?;
        let collect_people = !preferences.is_empty();
        let mut people = Vec::new();
        let staff_block = index.block("staff.dat")?;
        let fitness_records = match index.block("injury.dat") {
            Ok(block) => read_fitness(&mut source, block, staff_block.size / STAFF_SIZE as u64)?,
            Err(_) => Vec::new(),
        };
        let contracts = match index.block("contract.dat") {
            Ok(block) => read_contracts(&mut source, block)?,
            Err(_) => Contracts::default(),
        };
        let contract_links = match index.block("general.dat") {
            Ok(block) => {
                read_contract_links(&mut source, block, staff_block.size / STAFF_SIZE as u64)?
            }
            Err(_) => None,
        };
        if english_loan_rules.is_some()
            && let Some(links) = &contract_links
        {
            for club in &mut clubs {
                club.inbound_loans = club
                    .roster
                    .iter()
                    .filter(|&&id| {
                        usize::try_from(id)
                            .ok()
                            .and_then(|id| links.get(id))
                            .is_some_and(|&link| contracts.is_inbound_loan(id, club.id, link))
                    })
                    .count();
            }
        }
        let mut suspensions = match index.block("discipline.dat") {
            Ok(block) => {
                read_suspensions(&mut source, block, staff_block.size / STAFF_SIZE as u64)?
            }
            Err(_) => HashMap::new(),
        };
        let mut staff_in_order = true;
        visit_rows::<STAFF_SIZE>(&mut source, staff_block, |staff_offset, row| {
            let ordinal = (staff_offset - staff_block.offset) / STAFF_SIZE as u64;
            let staff_id = i32_at(row, 0);
            staff_in_order &= u64::try_from(staff_id) == Ok(ordinal);
            let id = i32_at(row, STAFF_PLAYER_OFFSET);
            let record = records.get(&id).filter(|_| id >= 0);
            if record.is_none() && !collect_people {
                return Ok(());
            }
            let preference_id = i32_at(row, STAFF_REFERENCE);
            if let Some(preference) = preferences.get_mut(&preference_id) {
                preference.owners += 1;
            }
            let club = i32_at(row, STAFF_CLUB_OFFSET);
            let club_id = club_lookup.contains_key(&club).then_some(club);
            let name_ids = STAFF_NAME_OFFSETS.map(|field| i32_at(row, field));
            let [first, last, common] =
                std::array::from_fn(|field| name_at(&names[field].texts, name_ids[field]));
            let full = format!("{first} {last}").trim().to_owned();
            let search = fold_search(&format!("{common} {full}"));
            let display = if common.is_empty() { &full } else { common };
            if collect_people && staff_id >= 0 {
                let name = if display.is_empty() {
                    format!("Pessoa #{staff_id}")
                } else {
                    display.to_owned()
                };
                let club_name = club_id
                    .map(|id| clubs[club_lookup[&id]].name.as_str())
                    .unwrap_or_default();
                people.push(Person {
                    id: staff_id,
                    search: fold_search(&format!("{search} {name} {club_name} #{staff_id}")),
                    name,
                    club: club_id,
                    job: row[61],
                });
            }
            let Some(&(offset, abilities, player_attributes, morale)) = record else {
                return Ok(());
            };
            let name = if display.is_empty() {
                format!("Jogador #{id}")
            } else {
                display.to_owned()
            };
            let search = if search.trim().is_empty() {
                fold_search(&name)
            } else {
                search
            };
            let mut player = Player {
                id,
                name,
                club_id,
                abilities,
                editable: true,
                offset,
                staff_offset,
                staff_id,
                no_loan_link: contract_links
                    .as_ref()
                    .and_then(|links| links.get(ordinal as usize))
                    .is_some_and(|links| links[1] == -1),
                name_ids,
                international: InternationalRecord {
                    caps: row[INTERNATIONAL_OFFSET],
                    goals: row[INTERNATIONAL_OFFSET + 1],
                    primary_only: None,
                },
                national_team: i32_at(row, 36),
                national_job: row[40],
                national_date: row[41..49].try_into().unwrap(),
                squad_flags: row[STAFF_SQUAD_OFFSET],
                euro_registration: row[STAFF_EURO_REGISTRATION_OFFSET],
                preference_id,
                morale,
                fitness: fitness_records.get(ordinal as usize).copied(),
                contracts: if u64::try_from(staff_id) == Ok(ordinal) {
                    contracts.resolve(
                        staff_id,
                        club_id.unwrap_or(-1),
                        contract_links.as_ref().map(|links| links[ordinal as usize]),
                    )
                } else if contract_links.is_none() {
                    contracts.resolve(staff_id, club_id.unwrap_or(-1), None)
                } else {
                    PlayerContracts::default()
                },
                suspensions: suspensions.remove(&(ordinal as u32)).unwrap_or_default(),
                birth: row[BIRTH_OFFSET..BIRTH_OFFSET + 10].try_into().unwrap(),
                nations: NATION_OFFSETS.map(|offset| i32_at(row, offset)),
                attributes: Attributes {
                    player: player_attributes,
                    staff: row[86..94].try_into().unwrap(),
                },
                search,
            };
            match linked.entry(id) {
                Entry::Vacant(entry) => {
                    entry.insert(player);
                }
                Entry::Occupied(mut entry) => {
                    entry.get_mut().editable = false;
                    // Prefer the person with a known club when old records share an ID.
                    if entry.get().club_id.is_none() && player.club_id.is_some() {
                        player.editable = false;
                        entry.insert(player);
                    }
                }
            }
            Ok(())
        })?;
        let mut players: Vec<_> = linked.into_values().collect();
        let release_queue = if staff_in_order
            && contract_links.is_some()
            && let Ok(transfer) = index.block("transfer.dat")
            && let Ok(national) = index.block("nat_club.dat")
            && national.size.is_multiple_of(CLUB_SIZE as u64)
        {
            let layout = TransferLayout {
                clubs: (club_block.size + national.size) / CLUB_SIZE as u64,
                staff: staff_block.size / STAFF_SIZE as u64,
            };
            ReleaseQueue::read(
                &mut source,
                transfer,
                index.entry_offset("transfer.dat"),
                layout,
            )?
            .map(|queue| (queue, layout))
        } else {
            None
        };
        let accepted_offers = match index.block("contract.dat") {
            Ok(block) if release_queue.is_some() => {
                AcceptedOffers::read(&mut source, block, index.entry_offset("contract.dat"))?
            }
            _ => None,
        };
        let history = match (
            index.block("player stats.dat"),
            index.block("player stats history.tmp"),
        ) {
            (Ok(stats), Ok(archive)) if players_indexed && staff_in_order => History::read(
                &mut source,
                stats,
                archive,
                player_block.size / PLAYER_SIZE as u64,
            )?,
            _ => None,
        };
        let active_stats = match index.block("player stats.dat") {
            Ok(stats) if players_indexed && staff_in_order => ActiveStats::read(
                &mut source,
                stats,
                index.entry_offset("player stats.dat"),
                player_block.size / PLAYER_SIZE as u64,
            )?,
            _ => None,
        };
        let national_teams = if staff_in_order {
            NationalTeams::read(&mut source, &index, current_date)?
        } else {
            None
        };
        if let Some(teams) = &national_teams {
            for player in &mut players {
                player.international.primary_only = teams.primary_only(player.staff_id);
            }
        }
        let general_links = index
            .block("general.dat")
            .ok()
            .filter(|_| contract_links.is_some())
            .map(|block| block.offset + LINK_START);
        if !staff_in_order {
            for player in &mut players {
                player.fitness = None;
                player.suspensions.clear();
            }
        }
        if clubs.is_empty() || players.is_empty() {
            return Err(invalid(
                "O save não contém clubes e jogadores reconhecíveis.",
            ));
        }
        players.sort_by_cached_key(|p| (fold_search(&p.name), p.id));
        let player_lookup = players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        people.sort_by_cached_key(|person| (fold_search(&person.name), person.id));
        let mut people_lookup = HashMap::new();
        for (i, person) in people.iter().enumerate() {
            people_lookup
                .entry(person.id)
                .and_modify(|unique| *unique = None)
                .or_insert(Some(i));
        }
        Ok(Self {
            source,
            length,
            clubs,
            club_lookup,
            players,
            player_lookup,
            edits: BTreeMap::new(),
            names,
            name_growth,
            name_edits: BTreeMap::new(),
            current_date,
            countries,
            identity_edits: BTreeMap::new(),
            international_edits: BTreeMap::new(),
            national_teams,
            call_up_edits: BTreeMap::new(),
            attribute_edits: BTreeMap::new(),
            preferences,
            preference_edits: BTreeMap::new(),
            squad_edits: BTreeMap::new(),
            suspension_edits: BTreeMap::new(),
            contract_edits: BTreeMap::new(),
            loan_edits: BTreeMap::new(),
            release_queue,
            english_loan_rules,
            release_edits: BTreeMap::new(),
            accepted_offers,
            transfer_edits: BTreeMap::new(),
            new_loan_edits: BTreeMap::new(),
            general_links,
            history,
            active_stats,
            history_edits: BTreeMap::new(),
            people,
            people_lookup,
        })
    }

    pub fn club(&self, id: i32) -> Option<&Club> {
        self.club_lookup.get(&id).map(|&i| &self.clubs[i])
    }

    pub fn player(&self, id: i32) -> Result<&Player> {
        self.player_lookup
            .get(&id)
            .map(|&i| &self.players[i])
            .ok_or_else(|| invalid("Jogador não encontrado neste save. Atualize a busca."))
    }

    pub fn has_career_history(&self, player: &Player) -> bool {
        self.history
            .as_ref()
            .is_some_and(|history| !history.entries(player.id).is_empty())
            || self
                .active_stats
                .as_ref()
                .is_some_and(|stats| stats.entries(player.id).next().is_some())
    }

    fn career_row(&self, player: &Player, id: u32) -> CareerRow<'_> {
        let current = id >= ACTIVE_FIRST;
        let (year, club_id, category, original, can_edit) = if current {
            let category = (id - ACTIVE_FIRST + 1) as u8;
            (
                0,
                player.club_id.unwrap_or(-1),
                category,
                self.active_stats.as_ref().unwrap().original(player.id, id),
                category != 6,
            )
        } else {
            let history = self.history.as_ref().unwrap();
            let (year, club, category, original) = history.row(id);
            (
                year,
                club,
                category,
                original,
                history.possible(player.id, id),
            )
        };
        CareerRow {
            id,
            current,
            year,
            club_id,
            category,
            original,
            club: self.club(club_id).map(|club| club.name.as_str()),
            pending: self
                .history_edits
                .get(&player.id)
                .and_then(|entries| entries.get(&id))
                .copied(),
            editable: player.editable && can_edit,
        }
    }

    pub fn career_history(
        &self,
        player: &Player,
        start: usize,
        limit: usize,
    ) -> Page<CareerRow<'_>> {
        let current = self
            .active_stats
            .iter()
            .flat_map(|stats| stats.entries(player.id));
        let archive = self
            .history
            .as_ref()
            .map_or(&[][..], |history| history.entries(player.id));
        let total = current.clone().count() + archive.len();
        Page {
            total,
            items: current
                .chain(archive.iter().copied().rev())
                .skip(start)
                .take(limit)
                .map(|id| self.career_row(player, id))
                .collect(),
        }
    }

    pub fn pending_career_history(&self, player: &Player) -> Vec<CareerRow<'_>> {
        let Some(edits) = self.history_edits.get(&player.id) else {
            return Vec::new();
        };
        edits
            .keys()
            .rev()
            .map(|&id| self.career_row(player, id))
            .collect()
    }

    pub fn stage_career_history(&mut self, id: i32, edits: &[(u32, CareerStats)]) -> Result<()> {
        let player = self.player(id)?;
        let unavailable = || invalid("Histórico de carreira indisponível para edição.");
        if !player.editable {
            return Err(unavailable());
        }
        let mut pending = self.history_edits.get(&id).cloned().unwrap_or_default();
        let (current, archived): (Vec<_>, Vec<_>) = edits
            .iter()
            .copied()
            .partition(|(id, _)| *id >= ACTIVE_FIRST);
        let active = pending.split_off(&ACTIVE_FIRST);
        if !archived.is_empty() {
            pending = self
                .history
                .as_ref()
                .ok_or_else(unavailable)?
                .prepare(id, &archived, pending)?;
        }
        let active = if current.is_empty() {
            active
        } else {
            self.active_stats
                .as_ref()
                .ok_or_else(unavailable)?
                .prepare(id, &current, active)?
        };
        pending.extend(active);
        self.league_total_after(player, &pending)?;
        if self.new_loan_edits.contains_key(&id) {
            self.loan_history(player, Some(&pending))?;
        }
        if pending.is_empty() {
            self.history_edits.remove(&id);
        } else {
            self.history_edits.insert(id, pending);
        }
        Ok(())
    }

    fn league_total_after(
        &self,
        player: &Player,
        edits: &BTreeMap<u32, CareerStats>,
    ) -> Result<Option<[i16; 2]>> {
        let unavailable = || invalid("O acumulado de liga pelo clube está indisponível.");
        let mut delta = [0; 2];
        if let Some(&after) = edits.get(&ACTIVE_LEAGUE) {
            let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
            delta = after.league_delta(active.original(player.id, ACTIVE_LEAGUE));
        }
        if let (Some(club), Some(history)) = (player.club_id, &self.history) {
            for (&row, &after) in edits.range(..ACTIVE_FIRST) {
                let (_, row_club, category, before) = history.row(row);
                if row_club == club && category == 2 {
                    for (total, difference) in delta.iter_mut().zip(after.league_delta(before)) {
                        *total += difference;
                    }
                }
            }
        }
        if delta == [0; 2] {
            return Ok(None);
        }
        let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
        active.league_after(player.id, delta).map(Some)
    }

    pub fn clubs(&self, query: &str, start: usize, limit: usize) -> Page<&Club> {
        let query = fold_search(query);
        page(
            self.clubs
                .iter()
                .filter(|club| matches_query(&club.search, &query)),
            start,
            limit,
        )
    }

    pub fn players(
        &self,
        query: &str,
        club_id: Option<i32>,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        let query = fold_search(query);
        page(
            self.players.iter().filter(|p| {
                club_id.is_none_or(|id| p.club_id == Some(id)) && matches_query(&p.search, &query)
            }),
            start,
            limit,
        )
    }

    pub fn pending(&self, player: &Player) -> Option<Abilities> {
        self.edits.get(&player.id).copied()
    }

    pub fn names(&self, player: &Player) -> [&str; 3] {
        self.resolve_names(player.name_ids)
    }

    pub fn pending_names<'a>(&'a self, player: &Player) -> Option<[&'a str; 3]> {
        self.name_edits.get(&player.id).map(|edits| {
            std::array::from_fn(|field| match &edits[field] {
                Some(NameEdit::New(name)) => name,
                Some(NameEdit::Reference(id)) => name_at(&self.names[field].texts, *id),
                None => name_at(&self.names[field].texts, player.name_ids[field]),
            })
        })
    }

    fn resolve_names(&self, ids: [i32; 3]) -> [&str; 3] {
        std::array::from_fn(|field| name_at(&self.names[field].texts, ids[field]))
    }

    pub fn supports_new_names(&self) -> [bool; 3] {
        self.name_growth.map(|growth| growth.is_some())
    }

    pub fn name_matches(
        &self,
        field: usize,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<&str>> {
        let table = self
            .names
            .get(field)
            .ok_or_else(|| invalid("Campo de nome inválido."))?;
        let query = fold_search(query);
        let mut seen = HashSet::new();
        Ok(page(
            table.texts.iter().map(|name| name.trim()).filter(|name| {
                !name.is_empty() && matches_query(&fold_search(name), &query) && seen.insert(*name)
            }),
            start,
            limit,
        ))
    }

    pub fn stage_profile(&mut self, id: i32, abilities: Abilities, names: [&str; 3]) -> Result<()> {
        let player = self.player(id)?;
        let original = player.name_ids;
        let mut edits = [None, None, None];
        for (field, name) in names.into_iter().enumerate() {
            let table = &self.names[field].texts;
            let name = name.trim();
            if name == name_at(table, original[field]) {
                continue;
            }
            if field == 2 && name.is_empty() {
                if table.first().is_some_and(|entry| entry.trim().is_empty()) {
                    edits[field] = Some(NameEdit::Reference(0));
                    continue;
                }
                return Err(invalid(
                    "Este save não tem uma referência vazia para remover o nome comum.",
                )
                .at("name-2"));
            }
            let existing = table
                .iter()
                .position(|entry| !name.is_empty() && entry.trim() == name)
                .and_then(|index| i32::try_from(index).ok());
            edits[field] = Some(match existing {
                Some(id) => NameEdit::Reference(id),
                None if self.name_growth[field].is_some() => {
                    if name.is_empty()
                        || name.chars().count() > 49
                        || name
                            .chars()
                            .any(|ch| ch.is_control() || u8::try_from(ch).is_err())
                    {
                        return Err(invalid(format!(
                            "{} deve ter de 1 a 49 caracteres do alfabeto Latin-1.",
                            ["O primeiro nome", "O sobrenome", "O nome comum"][field]
                        ))
                        .at(format!("name-{field}")));
                    }
                    NameEdit::New(name.to_owned())
                }
                None => {
                    return Err(invalid(format!(
                        "Escolha {} existente nas sugestões do save.",
                        ["um primeiro nome", "um sobrenome", "um nome comum"][field]
                    ))
                    .at(format!("name-{field}")));
                }
            });
        }
        self.stage(id, abilities)?;
        if edits.iter().all(Option::is_none) {
            self.name_edits.remove(&id);
        } else {
            self.name_edits.insert(id, edits);
        }
        Ok(())
    }

    pub fn country_matches(&self, query: &str, start: usize, limit: usize) -> Page<&str> {
        let query = fold_search(query);
        page(
            self.countries
                .iter()
                .filter(|country| matches_query(&country.search, &query))
                .map(|country| country.label.as_str()),
            start,
            limit,
        )
    }

    pub fn current_date(&self) -> Option<String> {
        self.current_date.map(Date::iso)
    }

    pub fn has_country_catalog(&self) -> bool {
        !self.countries.is_empty()
    }

    pub fn identity(&self, player: &Player) -> Identity {
        self.resolve_identity(IdentityEdit {
            birth: player.birth,
            nations: player.nations,
        })
    }

    pub fn pending_identity(&self, player: &Player) -> Option<Identity> {
        self.identity_edits
            .get(&player.id)
            .map(|&edit| self.resolve_identity(edit))
    }

    pub fn international(
        &self,
        player: &Player,
    ) -> (InternationalRecord, Option<InternationalRecord>) {
        (
            player.international,
            self.international_edits.get(&player.id).copied(),
        )
    }

    pub fn call_up(&self, player: &Player) -> Option<CallUp<'_>> {
        self.national_teams.as_ref()?.call_up(
            player.staff_id,
            player.national_team,
            player.squad_flags,
        )
    }

    pub fn call_up_options(&self, player: &Player) -> Option<Vec<(i32, &str)>> {
        let teams = self.national_teams.as_ref()?;
        self.current_date?;
        if !player.editable {
            return None;
        }
        let current = self.current_call_up_id(player);
        match self.call_up(player)? {
            CallUp::Selected { .. } if player.national_job == 11 && teams.editable(current) => {
                Some(vec![(current, teams.team_name(current)?)])
            }
            CallUp::Free
                if player.national_job == 0 && self.squad_state(player).injury.is_none() =>
            {
                let (nations, birth) = self
                    .identity_edits
                    .get(&player.id)
                    .map_or((player.nations, player.birth), |edit| {
                        (edit.nations, edit.birth)
                    });
                let age = i16::from_le_bytes([birth[8], birth[9]]);
                let international = self
                    .international_edits
                    .get(&player.id)
                    .unwrap_or(&player.international);
                let mut teams: Vec<_> = teams
                    .candidates(nations, international.caps, international.primary_only, age)
                    .collect();
                teams.sort_unstable_by_key(|&(_, name)| name);
                (!teams.is_empty()).then_some(teams)
            }
            _ => None,
        }
    }

    pub fn pending_call_up(&self, player: &Player) -> Option<(i32, Option<&str>)> {
        let &target = self.call_up_edits.get(&player.id)?;
        Some((target, self.national_teams.as_ref()?.team_name(target)))
    }

    pub fn current_call_up_id(&self, player: &Player) -> i32 {
        NationalTeams::selection_id(player.national_team, player.squad_flags)
    }

    pub fn stage_call_up(&mut self, id: i32, target: i32) -> Result<()> {
        let player = self.player(id)?;
        let mut edits = self.call_up_edits.clone();
        if target == self.current_call_up_id(player) {
            edits.remove(&id);
        } else {
            edits.insert(id, target);
        }
        self.call_up_plan(&edits)?;
        self.call_up_edits = edits;
        Ok(())
    }

    fn call_up_plan(&mut self, edits: &BTreeMap<i32, i32>) -> Result<CallUpPlan> {
        if edits.is_empty() {
            return Ok(CallUpPlan::default());
        }
        let unavailable =
            || invalid("A convocação solicitada está indisponível para este jogador.");
        let today = self.current_date.ok_or_else(unavailable)?;
        let teams = self.national_teams.as_ref().ok_or_else(unavailable)?;
        let mut changes = Vec::new();
        let mut patches = Vec::new();
        for (&id, &target) in edits {
            let player = self.player(id)?;
            let options = self.call_up_options(player).ok_or_else(unavailable)?;
            let from = self.current_call_up_id(player);
            if target == -1 && from == -1
                || target != -1 && !options.iter().any(|&(team, _)| team == target)
            {
                return Err(unavailable());
            }
            let (link, flags) = if target == -1 {
                (-1, 0)
            } else {
                teams.selection_link(target).ok_or_else(unavailable)?
            };
            let offset = player.staff_offset;
            changes.push(CallUpChange {
                staff: player.staff_id,
                from,
                to: target,
                moving_club: self.new_loan_edits.contains_key(&id),
            });
            patches.push(Patch::number(
                offset + 36,
                player.national_team as u32,
                link as u32,
            ));
            patches.push(Patch::bytes(
                offset + 40,
                [player.national_job],
                [if target == -1 { 0 } else { 11 }],
            ));
            let club_squad = if self.new_loan_edits.contains_key(&id) {
                CLUB_FIRST_TEAM
            } else {
                player.squad_flags & CLUB_SQUAD_MASK
            };
            patches.push(Patch::bytes(
                offset + STAFF_SQUAD_OFFSET as u64,
                [player.squad_flags],
                [club_squad | flags],
            ));
            if target != -1 && player.national_date != today.encode() {
                patches.push(Patch::bytes(
                    offset + 41,
                    player.national_date,
                    today.encode(),
                ));
            }
        }
        let mut plan = teams.plan(&mut self.source, &changes)?;
        plan.patches.extend(patches);
        Ok(plan)
    }

    fn resolve_identity(&self, edit: IdentityEdit) -> Identity {
        Identity {
            birth_date: Date::decode(edit.birth[..8].try_into().unwrap()).map(Date::iso),
            nationalities: edit.nations.map(|id| {
                if id == -1 {
                    return String::new();
                }
                self.countries
                    .iter()
                    .find(|country| country.id == id)
                    .map_or_else(|| format!("#{id}"), |country| country.label.clone())
            }),
        }
    }

    pub fn stage_full_profile(
        &mut self,
        id: i32,
        abilities: Abilities,
        names: [&str; 3],
        birth_date: &str,
        nationalities: [&str; 2],
    ) -> Result<()> {
        let player = self.player(id)?;
        let original = IdentityEdit {
            birth: player.birth,
            nations: player.nations,
        };
        let edited = self.prepare_identity(original, birth_date, nationalities)?;
        self.stage_profile(id, abilities, names)?;
        if edited == original {
            self.identity_edits.remove(&id);
        } else {
            self.identity_edits.insert(id, edited);
        }
        Ok(())
    }

    fn prepare_identity(
        &self,
        original: IdentityEdit,
        birth_date: &str,
        nationalities: [&str; 2],
    ) -> Result<IdentityEdit> {
        let visible = self.resolve_identity(original);
        let mut edited = original;
        if birth_date != visible.birth_date.as_deref().unwrap_or_default() {
            let current = self
                .current_date
                .ok_or_else(|| invalid("A data da carreira está indisponível.").at("birth-date"))?;
            edited.birth = Date::parse(birth_date)
                .and_then(|date| date.birth_record(current))
                .map_err(|error| error.at("birth-date"))?;
        }
        for (field, name) in nationalities.into_iter().enumerate() {
            let name = name.trim();
            if name == visible.nationalities[field] {
                continue;
            }
            edited.nations[field] = if field == 1 && name.is_empty() && self.has_country_catalog() {
                -1
            } else {
                self.countries
                    .iter()
                    .find(|country| country.label == name)
                    .ok_or_else(|| {
                        invalid(format!(
                            "Escolha uma {} nas sugestões do save.",
                            ["nacionalidade primária", "nacionalidade secundária"][field]
                        ))
                        .at(format!("nation-{field}"))
                    })?
                    .id
            };
        }
        if edited.nations != original.nations
            && edited.nations[0] >= 0
            && edited.nations[0] == edited.nations[1]
        {
            return Err(
                invalid("Escolha uma nacionalidade secundária diferente da primária.")
                    .at("nation-1"),
            );
        }
        Ok(edited)
    }

    pub fn attributes<'a>(
        &'a self,
        player: &'a Player,
    ) -> impl Iterator<Item = AttributeValue> + 'a {
        let edits = self.attribute_edits.get(&player.id);
        let original_goalkeeper = FIELDS[GOALKEEPER].raw(&player.attributes);
        let goalkeeper = edits
            .and_then(|edits| edits.get(&GOALKEEPER))
            .copied()
            .unwrap_or(original_goalkeeper);
        let ca = self.pending(player).unwrap_or(player.abilities).ca;
        FIELDS.iter().enumerate().map(move |(index, &field)| {
            let original_raw = field.raw(&player.attributes);
            let original = field.display(original_raw, player.abilities.ca, original_goalkeeper);
            let raw = edits
                .and_then(|edits| edits.get(&index))
                .copied()
                .unwrap_or(original_raw);
            field.value(raw, original_raw, original, ca, goalkeeper)
        })
    }

    pub fn stage_with_attributes(
        &mut self,
        id: i32,
        abilities: Abilities,
        names: [&str; 3],
        birth_date: &str,
        nationalities: [&str; 2],
        inputs: &[(&str, i32)],
    ) -> Result<()> {
        let player = self.player(id)?;
        let mut targets = BTreeMap::new();
        for &(key, value) in inputs {
            let index = FIELDS
                .iter()
                .position(|f| f.key == key)
                .ok_or_else(|| invalid("Campo de atributo desconhecido."))?;
            if targets.insert(index, value).is_some() {
                return Err(invalid("O mesmo atributo foi enviado mais de uma vez."));
            }
        }
        let mut edits = self.attribute_edits.get(&id).cloned().unwrap_or_default();
        let goalkeeper = targets
            .get(&GOALKEEPER)
            .or_else(|| edits.get(&GOALKEEPER))
            .copied()
            .unwrap_or_else(|| FIELDS[GOALKEEPER].raw(&player.attributes));
        for (index, value) in targets {
            let field = FIELDS[index];
            let original = field.raw(&player.attributes);
            let raw = field
                .encode(value, original, abilities.ca, goalkeeper)
                .map_err(|error| error.at(format!("attribute-{}", field.key)))?;
            if raw == original {
                edits.remove(&index);
            } else {
                edits.insert(index, raw);
            }
        }
        self.stage_full_profile(id, abilities, names, birth_date, nationalities)?;
        if edits.is_empty() {
            self.attribute_edits.remove(&id);
        } else {
            self.attribute_edits.insert(id, edits);
        }
        Ok(())
    }

    fn person(&self, id: i32) -> Option<&Person> {
        self.people_lookup
            .get(&id)
            .copied()
            .flatten()
            .map(|i| &self.people[i])
    }

    fn preference_target(&self, list: usize, id: i32) -> Option<PreferenceTarget> {
        if id == EMPTY {
            return None;
        }
        if is_club_list(list) {
            return Some(PreferenceTarget {
                id,
                name: self.club(id).map(|c| c.name.clone()),
                club: None,
            });
        }
        let person = self.person(id);
        Some(PreferenceTarget {
            id,
            name: person.map(|person| person.name.clone()),
            club: person
                .and_then(|person| person.club)
                .and_then(|id| self.club(id))
                .map(|club| club.name.clone()),
        })
    }

    pub fn preference_options(
        &self,
        list: usize,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<PreferenceTarget>> {
        if list >= 4 {
            return Err(invalid("Lista de preferências desconhecida."));
        }
        let query = fold_search(query);
        let choices = if is_club_list(list) {
            page(
                self.clubs
                    .iter()
                    .filter(|club| club.id >= 0 && matches_query(&club.search, &query))
                    .map(|club| club.id),
                start,
                limit,
            )
        } else {
            page(
                self.people
                    .iter()
                    .filter(|person| {
                        self.person(person.id).is_some() && matches_query(&person.search, &query)
                    })
                    .map(|person| person.id),
                start,
                limit,
            )
        };
        Ok(Page {
            total: choices.total,
            items: choices
                .items
                .into_iter()
                .filter_map(|id| self.preference_target(list, id))
                .collect(),
        })
    }

    pub fn preferences(&self, player: &Player) -> Option<Preferences> {
        let record = self.preferences.get(&player.preference_id)?;
        let targets = |lists: &RawPreferences| {
            std::array::from_fn(|list| lists[list].map(|id| self.preference_target(list, id)))
        };
        let club = player.club_id.and_then(|id| self.club(id));
        let manager = club.and_then(|club| {
            self.person(club.manager)
                .filter(|person| person.club == Some(club.id) && matches!(person.job, 5 | 12))
        });
        Some(Preferences {
            original: targets(&record.lists),
            pending: self.preference_edits.get(&player.id).map(targets),
            editable: player.editable && record.owners == 1,
            current_club: club.and_then(|club| self.preference_target(0, club.id)),
            manager: manager.and_then(|person| self.preference_target(2, person.id)),
        })
    }

    fn prepare_preferences(
        &self,
        player: &Player,
        lists: PreferenceIds,
    ) -> Result<Option<RawPreferences>> {
        let record = self.preferences.get(&player.preference_id).ok_or_else(|| {
            invalid("Este jogador não tem um registro de preferências disponível.")
        })?;
        let lists = lists.map(|slots| slots.map(|id| id.unwrap_or(EMPTY)));
        if record.lists == lists {
            return Ok(None);
        }
        if !player.editable || record.owners != 1 {
            return Err(invalid(
                "O vínculo de preferências deste jogador é ambíguo.",
            ));
        }
        for (list, slots) in lists.iter().enumerate() {
            for (slot, &id) in slots.iter().enumerate() {
                if id == record.lists[list][slot] || id == EMPTY {
                    continue;
                }
                let target_exists = if is_club_list(list) {
                    self.club(id).is_some()
                } else {
                    self.person(id).is_some()
                };
                if id < 0 || !target_exists {
                    return Err(invalid(
                        "Escolha um vínculo existente na busca de preferências.",
                    ));
                }
                if slots
                    .iter()
                    .enumerate()
                    .any(|(other, &value)| other != slot && value == id)
                {
                    return Err(invalid(
                        "Este vínculo já está na mesma lista de preferências.",
                    ));
                }
            }
        }
        Ok(Some(lists))
    }

    pub fn squad_state(&self, player: &Player) -> SquadState {
        SquadState {
            morale: player.morale,
            fitness: player.fitness.map(|record| record.values[0]),
            match_fitness: player.fitness.map(|record| record.values[1]),
            shirt_number: player.contracts.current.and_then(ContractState::number),
            squad_status: player
                .contracts
                .primary
                .map(|contract| (contract.role >> 4) & 7),
            transfer_status: player
                .contracts
                .primary
                .and_then(ContractState::transfer_status),
            injury: player
                .fitness
                .and_then(|record| record.injury)
                .map(|injury| injury.recovery),
        }
    }

    pub fn pending_squad_state(&self, player: &Player) -> Option<SquadState> {
        self.squad_edits.get(&player.id).copied()
    }

    pub fn suspensions<'a>(&'a self, player: &'a Player) -> impl Iterator<Item = Suspension> + 'a {
        let staged = self.suspension_edits.get(&player.id);
        player.suspensions.iter().map(move |record| {
            let value = staged
                .and_then(|edits| edits.get(&record.id))
                .copied()
                .unwrap_or(record.total);
            record.view(value)
        })
    }

    fn prepare_suspensions(player: &Player, changes: &[(u16, u16)]) -> Result<BTreeMap<u16, u16>> {
        let mut edits = BTreeMap::new();
        for &(id, value) in changes {
            let record = player
                .suspensions
                .iter()
                .find(|record| record.id == id)
                .ok_or_else(|| invalid("Suspensão indisponível para edição neste jogador."))?;
            record
                .validate(value)
                .map_err(|error| error.at(format!("suspension-{id}")))?;
            if edits.insert(id, value).is_some() {
                return Err(invalid("A mesma suspensão foi informada mais de uma vez."));
            }
        }
        edits.retain(|id, value| {
            player
                .suspensions
                .iter()
                .any(|record| record.id == *id && record.total != *value)
        });
        Ok(edits)
    }

    pub fn contract_terms(
        &self,
        player: &Player,
    ) -> Option<(ContractTerms, Option<ContractTerms>, bool)> {
        let record = player.contracts.primary?.terms?;
        let pending = self
            .contract_edits
            .get(&player.id)
            .copied()
            .map(ContractRecord::terms);
        let original = ContractRecord::terms(record.raw);
        let dates_editable = if original.trial {
            self.can_edit_trial(player)
        } else {
            record.dates_editable && self.current_date.is_some()
        };
        Some((original, pending, dates_editable))
    }

    pub fn contract_club(&self, player: &Player) -> Option<&str> {
        self.club_lookup
            .get(&player.contracts.primary?.club)
            .map(|&index| self.clubs[index].name.as_str())
    }

    pub fn can_change_contract_duration(&self, player: &Player) -> bool {
        player.editable
            && player.no_loan_link
            && self.current_date.is_some()
            && player.contracts.primary.is_some_and(|contract| {
                player.club_id == Some(contract.club) && contract.duration_available()
            })
            && self.release_queue.as_ref().is_some_and(|(queue, _)| {
                !queue.contains(player.staff_id) && !queue.has_agreed_deal(player.staff_id)
            })
    }

    fn can_edit_trial(&self, player: &Player) -> bool {
        let (Some(primary), Some(club), Some(today), Some((queue, _))) = (
            player.contracts.primary,
            player.club_id.and_then(|id| self.club(id)),
            self.current_date,
            self.release_queue.as_ref(),
        ) else {
            return false;
        };
        player.editable
            && player.no_loan_link
            && primary.club == club.id
            && club.indexed
            && club
                .roster
                .iter()
                .filter(|&&id| id == player.staff_id)
                .count()
                == 1
            && !queue.contains(player.staff_id)
            && !queue.has_agreed_deal(player.staff_id)
            && primary.terms.is_some_and(|record| {
                let terms = ContractRecord::terms(record.raw);
                terms.trial
                    && terms
                        .ends_on
                        .as_deref()
                        .is_some_and(|end| record.prepare_trial_end(end, Some(today)).is_ok())
            })
    }

    pub fn loan_contract(&self, player: &Player) -> Option<LoanContract> {
        let loan = player.contracts.loan?;
        let period = loan.loan_period?;
        let club = self.club_lookup.get(&loan.club)?;
        let pending = self.loan_edits.get(&player.id);
        let return_scheduled = loan.ending_loan();
        let editable =
            self.current_date.is_some() && player.contracts.primary.is_some() && !return_scheduled;
        Some(LoanContract {
            club: self.clubs[*club].name.clone(),
            starts_on: period.start.iso(),
            ends_on: period.end.iso(),
            pending_end: pending.map(|edit| edit.end.iso()),
            editable,
            early_return_on: self.early_loan_return(player).map(Date::iso),
            return_scheduled,
            pending_return: pending.is_some_and(|edit| edit.recall),
            wage_share: (period.wage_share >= 0).then_some(period.wage_share),
            allow_cup_matches: period.allow_cup_matches,
            allow_parent_matches: period.allow_parent_matches,
        })
    }

    fn early_loan_return(&self, player: &Player) -> Option<Date> {
        let loan = player.contracts.loan?;
        let period = loan.loan_period?;
        let parent = player.contracts.primary?;
        let tomorrow = self.current_date?.next_day()?;
        (!loan.ending_loan()
            && tomorrow >= period.start
            && tomorrow <= period.end
            && parent.ends_on.is_some_and(|end| end >= tomorrow))
        .then_some(tomorrow)
    }

    pub fn release_status(&self, player: &Player) -> Option<(bool, Option<i32>)> {
        let (queue, _) = self.release_queue.as_ref()?;
        if queue.contains(player.staff_id) {
            return Some((true, None));
        }
        let primary = player.contracts.primary?;
        let today = self.current_date?;
        (player.editable
            && player.no_loan_link
            && !queue.has_agreed_deal(player.staff_id)
            && player.club_id == Some(primary.club)
            && primary.unflagged_fixed_term()
            && primary.terms.is_some_and(|record| record.dates_editable)
            && primary.ends_on.is_some_and(|end| end > today))
        .then(|| (false, self.release_edits.get(&player.id).copied()))
    }

    pub fn future_transfer(&self, player: &Player) -> Option<FutureTransfer<'_>> {
        let (queue, _) = self.release_queue.as_ref()?;
        let deal = queue.future_deal(player.staff_id)?;
        let club = self.club(deal.destination)?;
        let terms = self
            .accepted_offers
            .as_ref()
            .and_then(|offers| offers.agreed_terms(player.staff_id, club.id, deal.slot));
        Some(FutureTransfer {
            club_id: deal.destination,
            club: &club.name,
            date: deal.date.iso(),
            fee: deal.fee,
            wage: terms.and_then(|terms| terms.wage),
            contract_end: terms
                .and_then(|terms| terms.fixed_end)
                .filter(|&end| end > deal.date)
                .map(Date::iso),
        })
    }

    pub fn pending_transfer(&self, player: &Player) -> Option<FutureTransfer<'_>> {
        let deal = self.transfer_edits.get(&player.id)?;
        let club = self.club(deal.destination)?;
        Some(FutureTransfer {
            club_id: deal.destination,
            club: &club.name,
            date: deal.date.iso(),
            fee: deal.fee,
            wage: Some(deal.wage),
            contract_end: Some(deal.contract_end.iso()),
        })
    }

    pub fn can_schedule_transfer(&self, player: &Player) -> bool {
        matches!(self.release_status(player), Some((false, _)))
            && player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|club| club.indexed)
            && self
                .release_queue
                .as_ref()
                .is_some_and(|(queue, _)| !queue.has_existing_offer(player.staff_id))
            && self
                .accepted_offers
                .as_ref()
                .is_some_and(|offers| !offers.contains(player.staff_id))
    }

    pub fn can_create_loan(&self, player: &Player) -> bool {
        self.can_schedule_transfer(player)
            && self.general_links.is_some()
            && player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|club| {
                    club.nation >= 0
                        && club
                            .roster
                            .iter()
                            .filter(|&&id| id == player.staff_id)
                            .count()
                            == 1
                })
            && self
                .loan_history(player, self.history_edits.get(&player.id))
                .is_ok()
    }

    fn loan_history(
        &self,
        player: &Player,
        edits: Option<&BTreeMap<u32, CareerStats>>,
    ) -> Result<LoanHistory> {
        let unavailable =
            || invalid("O histórico do clube de origem está indisponível para o empréstimo.");
        let origin = player
            .club_id
            .and_then(|id| self.club(id))
            .ok_or_else(unavailable)?;
        let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
        let needs_archive = active.has_linked_records(player.id)
            || edits.is_some_and(|rows| rows.range(ACTIVE_FIRST..).next().is_some());
        let year = self
            .countries
            .iter()
            .find(|country| country.id == origin.nation)
            .and_then(|country| country.archive_year)
            .filter(|year| (1800..=9999).contains(year));
        if needs_archive
            && (year.is_none()
                || !self
                    .history
                    .as_ref()
                    .is_some_and(|history| history.can_append(player.id)))
        {
            return Err(unavailable());
        }
        Ok(LoanHistory {
            player: player.id,
            origin: origin.id,
            year,
        })
    }

    pub fn pending_new_loan(&self, player: &Player) -> Option<PendingLoan<'_>> {
        let loan = self.new_loan_edits.get(&player.id)?;
        let club = self.club(loan.destination)?;
        Some(PendingLoan {
            club: &club.name,
            club_id: club.id,
            end: loan.end.iso(),
            wage_share: loan.wage_share,
            allow_cup_matches: loan.allow_cup_matches,
            allow_parent_matches: loan.allow_parent_matches,
        })
    }

    fn validate_loan_nationality(
        &self,
        player: &Player,
        destination: &Club,
        nationalities: [i32; 2],
    ) -> Result<()> {
        let country = self
            .countries
            .iter()
            .find(|country| country.id == destination.nation);
        if nationalities.contains(&destination.nation)
            || country.is_some_and(|country| country.admits_foreign_loans)
        {
            return Ok(());
        }
        if country.is_some_and(|country| country.english_work_permits) {
            let exempt = self.countries.iter().any(|country| {
                (country.eu_nationality && nationalities.contains(&country.id))
                    || (country.swiss_nationality && nationalities[0] == country.id)
            });
            let has_work_permit = player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|origin| origin.nation == destination.nation)
                && self.release_queue.as_ref().is_some_and(|(queue, _)| {
                    queue.has_work_permit(player.staff_id, destination.nation)
                });
            if exempt || has_work_permit {
                return Ok(());
            }
            return Err(invalid(
                "O empréstimo direto para a Inglaterra exige isenção ou licença inglesa válida e contrato em outro clube inglês.",
            )
            .at("new-loan-club"));
        }
        Err(invalid("As regras de admissão para este empréstimo estão indisponíveis. Escolha um clube de um país de nacionalidade do jogador ou da Argentina com a liga ativa.")
            .at("new-loan-club"))
    }

    fn english_loan_club(&self, club: &Club) -> bool {
        self.countries
            .iter()
            .any(|country| country.id == club.nation && country.english_loan_rules)
    }

    fn validate_english_loan_admission(&self, origin: &Club, destination: &Club) -> Result<()> {
        let Some(rules) = self
            .english_loan_rules
            .filter(|_| self.english_loan_club(destination))
        else {
            return Ok(());
        };
        if rules.restricted_division == Some(destination.division)
            && origin.division == destination.division
        {
            return Err(invalid(
                "Esta versão do jogo veta empréstimos entre clubes da primeira divisão inglesa.",
            )
            .at("new-loan-club"));
        }
        if self
            .current_date
            .is_some_and(|date| !date.english_loan_window_open())
        {
            return Err(invalid(
                "A janela de empréstimos na Inglaterra está fechada na data da carreira.",
            )
            .at("new-loan-club"));
        }
        Ok(())
    }

    fn english_loan_count_change(&self, club: &Club, added: usize) -> Result<(u64, u8, u8)> {
        let (queue, _) = self.release_queue.as_ref().unwrap();
        let change = queue.loan_count_change(club.id, added)?;
        if let Some(rules) = self.english_loan_rules {
            if change.2 > rules.seasonal {
                return Err(invalid(
                    "O clube de destino atingiu a cota de empréstimos da temporada.",
                )
                .at("new-loan-club"));
            }
            if club.inbound_loans + added > rules.simultaneous {
                return Err(invalid(
                    "O clube de destino atingiu a cota de empréstimos simultâneos.",
                )
                .at("new-loan-club"));
            }
        }
        Ok(change)
    }

    fn prepare_new_loan(
        &self,
        player: &Player,
        input: NewLoanRequest<'_>,
        staged_contract: Option<[u8; TERMS_SIZE]>,
        nationalities: [i32; 2],
    ) -> Result<PlannedLoan> {
        if !self.can_create_loan(player) {
            return Err(invalid("O empréstimo está indisponível para este jogador."));
        }
        let origin = self.club(player.club_id.unwrap()).unwrap();
        let destination = self
            .club(input.club_id)
            .filter(|club| club.indexed && club.id != origin.id && club.nation >= 0)
            .ok_or_else(|| {
                invalid("Escolha outro clube de destino com país reconhecido.").at("new-loan-club")
            })?;
        self.validate_loan_nationality(player, destination, nationalities)?;
        self.validate_english_loan_admission(origin, destination)?;
        let reserved = self
            .new_loan_edits
            .iter()
            .filter(|&(id, loan)| *id != player.id && loan.destination == destination.id)
            .count();
        if self.english_loan_club(destination) {
            self.english_loan_count_change(destination, reserved + 1)?;
        }
        if destination.roster.contains(&player.staff_id)
            || destination.roster.iter().filter(|&&id| id == -1).count() <= reserved
        {
            return Err(
                invalid("O elenco de destino está sem vagas para o empréstimo.")
                    .at("new-loan-club"),
            );
        }
        let primary = player.contracts.primary.unwrap();
        let terms = staged_contract
            .or(primary.terms.map(|record| record.raw))
            .unwrap();
        if !(0..=i32_at(&terms, 0)).contains(&input.wage_share) {
            return Err(invalid(
                "A contribuição semanal deve ficar entre zero e o salário do contrato principal.",
            )
            .at("new-loan-wage"));
        }
        let end = Date::parse(input.end).map_err(|_| {
            invalid("Informe uma data válida para o término do empréstimo.").at("new-loan-end")
        })?;
        let today = self.current_date.unwrap();
        if !(1..=i32::from(i16::MAX)).contains(&end.days_since(today))
            || Date::decode(terms[33..41].try_into().unwrap()).is_none_or(|expiry| end > expiry)
        {
            return Err(invalid(
                "O empréstimo deve terminar depois da data da carreira e até o fim do contrato principal.",
            ).at("new-loan-end"));
        }
        Ok(PlannedLoan {
            destination: destination.id,
            end,
            wage_share: input.wage_share,
            allow_cup_matches: input.allow_cup_matches,
            allow_parent_matches: input.allow_parent_matches,
        })
    }

    fn prepare_transfer(
        &self,
        player: &Player,
        input: TransferRequest<'_>,
        staged_contract: Option<[u8; TERMS_SIZE]>,
    ) -> Result<PlannedTransfer> {
        if !self.can_schedule_transfer(player) {
            return Err(invalid(
                "A transferência está indisponível para este jogador.",
            ));
        }
        let offers = self.accepted_offers.as_ref().unwrap();
        let others =
            self.transfer_edits.len() - usize::from(self.transfer_edits.contains_key(&player.id));
        if !offers.has_room(others) {
            return Err(invalid(
                "O catálogo de ofertas contratuais atingiu o limite do jogo.",
            ));
        }
        if player.club_id == Some(input.club_id)
            || !self.club(input.club_id).is_some_and(|club| club.indexed)
        {
            return Err(
                invalid("Escolha um clube de destino diferente do clube atual.")
                    .at("transfer-club"),
            );
        }
        if input.fee < 0 {
            return Err(
                invalid("Informe um valor de transferência igual ou superior a zero.")
                    .at("transfer-fee"),
            );
        }
        if !(0..=MAX_WAGE).contains(&input.wage) {
            return Err(invalid(format!(
                "Informe um salário semanal entre £0 e £{MAX_WAGE}."
            ))
            .at("transfer-wage"));
        }
        let today = self.current_date.unwrap();
        let date = Date::parse(input.date).map_err(|_| {
            invalid("Informe uma data válida para a transferência.").at("transfer-date")
        })?;
        let contract_end = Date::parse(input.contract_end).map_err(|_| {
            invalid("Informe uma data válida para o término do novo contrato.").at("transfer-end")
        })?;
        let current_end = staged_contract
            .and_then(|bytes| Date::decode(bytes[33..41].try_into().unwrap()))
            .or_else(|| {
                player
                    .contracts
                    .primary
                    .and_then(|contract| contract.ends_on)
            });
        if !(1..=i32::from(i16::MAX)).contains(&date.days_since(today))
            || current_end.is_none_or(|end| date >= end)
        {
            return Err(invalid(
                "A transferência deve ocorrer depois da data da carreira e antes do fim do contrato atual.",
            ).at("transfer-date"));
        }
        // The game processes an agreed transfer on its saved date even when the
        // destination's window is closed. New loans follow the admission rules.
        if !(1..=i32::from(i16::MAX)).contains(&contract_end.days_since(date)) {
            return Err(invalid(
                "O novo contrato deve terminar depois da transferência e dentro de 32.767 dias.",
            )
            .at("transfer-end"));
        }
        Ok(PlannedTransfer {
            owner: player.staff_id,
            destination: input.club_id,
            booked_on: today,
            date,
            fee: input.fee,
            wage: input.wage,
            contract_end,
        })
    }

    pub fn stage_player_profile(&mut self, id: i32, input: ProfileEdit<'_>) -> Result<()> {
        let player = self.player(id)?;
        let original_international = player.international;
        let current_international = self
            .international_edits
            .get(&id)
            .copied()
            .unwrap_or(original_international);
        let international = input.international.map(|mut record| {
            record.primary_only = record.primary_only.or(current_international.primary_only);
            record
        });
        if let Some(record) = international
            && (record.caps, record.goals)
                != (original_international.caps, original_international.goals)
            && record.caps == 0
            && record.goals != 0
        {
            return Err(invalid(
                "Informe pelo menos uma partida pela seleção para registrar gols.",
            )
            .at("international-goals"));
        }
        if international.is_some_and(|record| record.primary_only.is_some())
            && original_international.primary_only.is_none()
        {
            return Err(invalid(
                "A restrição à nacionalidade primária está indisponível neste save.",
            )
            .at("international-primary-only"));
        }
        if let (Some(&target), Some(teams)) = (self.call_up_edits.get(&id), &self.national_teams)
            && target != -1
        {
            let identity = self.prepare_identity(
                IdentityEdit {
                    birth: player.birth,
                    nations: player.nations,
                },
                input.birth_date,
                input.nationalities,
            )?;
            let record = international.unwrap_or(current_international);
            let age = i16::from_le_bytes([identity.birth[8], identity.birth[9]]);
            if !teams
                .candidates(identity.nations, record.caps, record.primary_only, age)
                .any(|(team, _)| team == target)
            {
                let field = if record.primary_only != current_international.primary_only {
                    "international-primary-only"
                } else if record.caps != current_international.caps {
                    "international-caps"
                } else if identity.birth
                    != self
                        .identity_edits
                        .get(&id)
                        .map_or(player.birth, |edit| edit.birth)
                {
                    "birth-date"
                } else {
                    "profile-national"
                };
                return Err(invalid("Desfaça a convocação pendente antes de alterar a elegibilidade para essa seleção.").at(field));
            }
        }
        if [
            input.release_compensation.is_some(),
            input.transfer.is_some(),
            input.new_loan.is_some(),
        ]
        .into_iter()
        .filter(|&chosen| chosen)
        .count()
            > 1
        {
            return Err(invalid("Escolha uma movimentação por jogador.").at("profile-contract"));
        }
        if let Some(compensation) = input.release_compensation {
            if compensation < 0 {
                return Err(
                    invalid("Informe uma indenização em libras igual ou superior a zero.")
                        .at("release-compensation"),
                );
            }
            if !matches!(self.release_status(player), Some((false, _))) {
                return Err(invalid("A dispensa está indisponível para este jogador."));
            }
            let (queue, _) = self.release_queue.as_ref().unwrap();
            let others =
                self.release_edits.len() - usize::from(self.release_edits.contains_key(&id));
            if !queue.has_room(others) {
                return Err(invalid("A fila de dispensas atingiu o limite do jogo."));
            }
        }
        let original_squad = self.squad_state(player);
        if input.trial_end.is_some() && (input.contract.is_some() || !self.can_edit_trial(player)) {
            return Err(
                invalid("O período de teste está indisponível para edição.").at("trial-end")
            );
        }
        let mut contract = input
            .contract
            .map(|terms| {
                let record = player
                    .contracts
                    .primary
                    .and_then(|contract| contract.terms)
                    .ok_or_else(|| {
                        invalid("Os termos do contrato estão indisponíveis para edição.")
                    })?;
                if terms.rolling != ContractRecord::terms(record.raw).rolling
                    && (!self.can_change_contract_duration(player)
                        || input.release_compensation.is_some()
                        || input.transfer.is_some()
                        || input.new_loan.is_some())
                {
                    return Err(invalid("Altere a vigência em um contrato sem empréstimo ou movimentação acertada ou pendente.")
                        .at("contract-duration"));
                }
                let bytes = record
                    .prepare(terms, self.current_date)
                    .map_err(|error| error.at("profile-contract"))?;
                Ok::<_, Error>((bytes != record.raw).then_some(bytes))
            })
            .transpose()?;
        if let Some(end) = input.trial_end {
            let record = player
                .contracts
                .primary
                .and_then(|contract| contract.terms)
                .ok_or_else(|| invalid("O contrato de teste está indisponível.").at("trial-end"))?;
            let bytes = record.prepare_trial_end(end, self.current_date)?;
            contract = Some((bytes != record.raw).then_some(bytes));
        }
        let new_loan = input
            .new_loan
            .map(|request| {
                let pending_contract =
                    contract.unwrap_or_else(|| self.contract_edits.get(&id).copied());
                let identity = self.prepare_identity(
                    IdentityEdit {
                        birth: player.birth,
                        nations: player.nations,
                    },
                    input.birth_date,
                    input.nationalities,
                )?;
                self.prepare_new_loan(player, request, pending_contract, identity.nations)
                    .map_err(|error| error.at("new-loan-fields"))
            })
            .transpose()?;
        let transfer = input
            .transfer
            .map(|request| {
                let pending_contract =
                    contract.unwrap_or_else(|| self.contract_edits.get(&id).copied());
                self.prepare_transfer(player, request, pending_contract)
                    .map_err(|error| error.at("transfer-fields"))
            })
            .transpose()?;
        let loan = if input.loan_recall {
            if input.loan_end.is_some() {
                return Err(invalid(
                    "Escolha entre antecipar o retorno e informar uma data de término.",
                ));
            }
            let end = self.early_loan_return(player).ok_or_else(|| {
                invalid("O retorno antecipado está indisponível para este jogador.")
            })?;
            Some(Some(LoanEdit { end, recall: true }))
        } else if let Some(end) = input.loan_end {
            let period = player
                .contracts
                .loan
                .filter(|loan| !loan.ending_loan())
                .and_then(|loan| loan.loan_period)
                .ok_or_else(|| invalid("O empréstimo está indisponível para edição."))?;
            let end = Date::parse(end).map_err(|_| {
                invalid("Informe uma data válida para o fim do empréstimo.").at("loan-end")
            })?;
            if end == period.end {
                Some(None)
            } else {
                let today = self
                    .current_date
                    .filter(|_| player.contracts.primary.is_some())
                    .ok_or_else(|| invalid("O empréstimo está indisponível para edição."))?;
                if end < period.start || !(1..=i32::from(i16::MAX)).contains(&end.days_since(today))
                {
                    return Err(invalid(
                        "O prazo do empréstimo deve ser posterior à data da carreira e respeitar sua data de início.",
                    ).at("loan-end"));
                }
                Some(Some(LoanEdit { end, recall: false }))
            }
        } else {
            None
        };
        if let Some(period) = player.contracts.loan.and_then(|loan| loan.loan_period) {
            let original = player.contracts.primary.and_then(|primary| primary.ends_on);
            let primary = contract
                .unwrap_or_else(|| self.contract_edits.get(&id).copied())
                .and_then(|bytes| Date::decode(bytes[33..41].try_into().unwrap()))
                .or(original);
            let end = loan
                .unwrap_or_else(|| self.loan_edits.get(&id).copied())
                .map(|edit| edit.end)
                .unwrap_or(period.end);
            if (end != period.end || primary != original)
                && primary.is_some_and(|primary| end > primary)
            {
                return Err(invalid(
                    "O empréstimo deve terminar até a data de término do contrato principal.",
                )
                .at("loan-end"));
            }
        }
        let suspensions = input
            .suspensions
            .map(|changes| Self::prepare_suspensions(player, changes))
            .transpose()?;
        if let Some(state) = input.squad_state {
            state
                .validate(original_squad)
                .map_err(|error| error.at("profile-squad"))?;
            if state.injury != original_squad.injury {
                let record = player.fitness.and_then(|record| record.injury);
                let (Some(record), Some(recovery)) = (record, state.injury) else {
                    return Err(invalid(
                        "O save não oferece uma lesão ativa disponível para edição.",
                    ));
                };
                record
                    .days_bytes(recovery)
                    .map_err(|error| error.at("injury-full_days"))?;
            }
        }
        let preferences = match input.preferences {
            Some(lists) => Some(
                self.prepare_preferences(self.player(id)?, lists)
                    .map_err(|error| error.at("profile-preferences"))?,
            ),
            None => None,
        };
        self.stage_with_attributes(
            id,
            input.abilities,
            input.names,
            input.birth_date,
            input.nationalities,
            input.attributes,
        )?;
        if let Some(record) = international {
            if record == original_international {
                self.international_edits.remove(&id);
            } else {
                self.international_edits.insert(id, record);
            }
        }
        match preferences {
            Some(Some(lists)) => {
                self.preference_edits.insert(id, lists);
            }
            Some(None) => {
                self.preference_edits.remove(&id);
            }
            None => {}
        }
        if let Some(state) = input.squad_state {
            if state == original_squad {
                self.squad_edits.remove(&id);
            } else {
                self.squad_edits.insert(id, state);
            }
        }
        if let Some(edits) = suspensions {
            if edits.is_empty() {
                self.suspension_edits.remove(&id);
            } else {
                self.suspension_edits.insert(id, edits);
            }
        }
        match contract {
            Some(Some(bytes)) => {
                self.contract_edits.insert(id, bytes);
            }
            Some(None) => {
                self.contract_edits.remove(&id);
            }
            None => {}
        }
        match loan {
            Some(Some(bytes)) => {
                self.loan_edits.insert(id, bytes);
            }
            Some(None) => {
                self.loan_edits.remove(&id);
            }
            None => {}
        }
        if let Some(compensation) = input.release_compensation {
            self.release_edits.insert(id, compensation);
        } else {
            self.release_edits.remove(&id);
        }
        if let Some(deal) = transfer {
            self.transfer_edits.insert(id, deal);
        } else {
            self.transfer_edits.remove(&id);
        }
        if let Some(loan) = new_loan {
            self.new_loan_edits.insert(id, loan);
        } else {
            self.new_loan_edits.remove(&id);
        }
        Ok(())
    }

    pub fn changed_players(&self) -> impl Iterator<Item = &Player> {
        self.edits
            .keys()
            .chain(self.name_edits.keys())
            .chain(self.identity_edits.keys())
            .chain(self.international_edits.keys())
            .chain(self.call_up_edits.keys())
            .chain(self.attribute_edits.keys())
            .chain(self.preference_edits.keys())
            .chain(self.squad_edits.keys())
            .chain(self.suspension_edits.keys())
            .chain(self.contract_edits.keys())
            .chain(self.loan_edits.keys())
            .chain(self.release_edits.keys())
            .chain(self.transfer_edits.keys())
            .chain(self.new_loan_edits.keys())
            .chain(self.history_edits.keys())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| &self.players[self.player_lookup[&id]])
    }

    pub fn stage(&mut self, id: i32, after: Abilities) -> Result<()> {
        let player = self.player(id)?;
        if !player.editable {
            return Err(invalid(
                "Este registro tem mais de um vínculo de jogador no save. A edição está indisponível.",
            ));
        }
        let before = player.abilities;
        for (field, original, new) in [("ca", before.ca, after.ca), ("pa", before.pa, after.pa)] {
            if original != new && !(1..=200).contains(&new) {
                return Err(invalid("Digite um valor de 1 a 200.").at(field));
            }
        }
        if before == after {
            self.edits.remove(&id);
        } else {
            self.edits.insert(id, after);
        }
        Ok(())
    }

    pub fn changes(&self) -> Vec<Change> {
        self.edits
            .iter()
            .map(|(&id, &after)| Change {
                player_id: id,
                before: self.players[self.player_lookup[&id]].abilities,
                after,
            })
            .collect()
    }

    pub fn discard(&mut self) {
        self.edits.clear();
        self.name_edits.clear();
        self.identity_edits.clear();
        self.international_edits.clear();
        self.call_up_edits.clear();
        self.attribute_edits.clear();
        self.preference_edits.clear();
        self.squad_edits.clear();
        self.suspension_edits.clear();
        self.contract_edits.clear();
        self.loan_edits.clear();
        self.release_edits.clear();
        self.transfer_edits.clear();
        self.new_loan_edits.clear();
        self.history_edits.clear();
    }

    fn build_new_loans(
        &self,
        edits: &mut Vec<Patch>,
    ) -> Result<Vec<[u8; crate::contracts::CONTRACT_SIZE]>> {
        if self.new_loan_edits.is_empty() {
            return Ok(Vec::new());
        }
        let offers = self.accepted_offers.as_ref().unwrap();
        let links = self.general_links.unwrap();
        let today = self.current_date.unwrap();
        let mut reserved = HashSet::new();
        let mut rows = Vec::new();
        for (&id, &loan) in &self.new_loan_edits {
            let player = self.player(id)?;
            let destination = self.club(loan.destination).unwrap();
            let nationalities = self
                .identity_edits
                .get(&id)
                .map_or(player.nations, |identity| identity.nations);
            self.validate_loan_nationality(player, destination, nationalities)?;
            self.validate_english_loan_admission(
                self.club(player.club_id.unwrap()).unwrap(),
                destination,
            )?;
            let slot = destination
                .roster
                .iter()
                .enumerate()
                .find(|&(slot, &owner)| owner == -1 && reserved.insert((destination.id, slot)))
                .map(|(slot, _)| slot)
                .ok_or_else(|| invalid("O elenco de destino está sem vagas para o empréstimo."))?;
            let index = offers.loan_index(rows.len())?;
            rows.push(loan_record(player.staff_id, today, loan));
            edits.extend([
                Patch::number(
                    player.staff_offset + STAFF_CLUB_OFFSET as u64,
                    player.club_id.unwrap() as u32,
                    destination.id as u32,
                ),
                Patch::number(
                    links + player.staff_id as u64 * LINK_SIZE as u64 + 4,
                    u32::MAX,
                    index,
                ),
                Patch::number(
                    destination.offset + CLUB_ROSTER_OFFSET as u64 + slot as u64 * 4,
                    u32::MAX,
                    player.staff_id as u32,
                ),
            ]);
            let squad = (player.squad_flags & !CLUB_SQUAD_MASK) | CLUB_FIRST_TEAM;
            // A staged call-up already writes both squad fields in the same byte.
            if squad != player.squad_flags && !self.call_up_edits.contains_key(&id) {
                edits.push(Patch::bytes(
                    player.staff_offset + STAFF_SQUAD_OFFSET as u64,
                    [player.squad_flags],
                    [squad],
                ));
            }
            // The transfer manager marks this registration state as loaned out.
            if player.euro_registration == 2 {
                edits.push(Patch::bytes(
                    player.staff_offset + STAFF_EURO_REGISTRATION_OFFSET as u64,
                    [player.euro_registration],
                    [0x10],
                ));
            }
        }
        Ok(rows)
    }

    pub fn export(&mut self, destination: &Path) -> Result<()> {
        if self.changed_players().next().is_none() {
            return Err(invalid("Prepare ao menos uma alteração antes de exportar."));
        }
        let filename = destination
            .file_name()
            .ok_or_else(|| invalid("Escolha um nome para a cópia."))?;
        if !destination
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("sav"))
            || filename.to_string_lossy().contains(':')
        {
            return Err(invalid("Escolha um nome de arquivo com a extensão .sav."));
        }
        let directory = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let directory = fs::canonicalize(directory)?;
        let destination = directory.join(filename);
        if destination.symlink_metadata().is_ok() {
            return Err(Error::DestinationExists);
        }
        let mut league_totals = BTreeMap::new();
        for (&id, history) in &self.history_edits {
            if let Some(total) = self.league_total_after(self.player(id)?, history)? {
                league_totals.insert(id, total);
            }
        }
        let (temporary, mut output) = Temporary::create(&directory)?;
        self.source.seek(SeekFrom::Start(0))?;
        if io::copy(&mut self.source, &mut output)? != self.length {
            return Err(invalid(
                "O save de origem mudou durante a sessão. Abra o arquivo novamente.",
            ));
        }
        let mut edits: Vec<_> = self
            .changes()
            .into_iter()
            .map(|change| {
                Patch::bytes(
                    self.players[self.player_lookup[&change.player_id]].offset,
                    change.before.encode(),
                    change.after.encode(),
                )
            })
            .collect();
        let call_ups = self.call_up_plan(&self.call_up_edits.clone())?;
        edits.extend(call_ups.patches);
        if let Some(history) = &self.history {
            for rows in self.history_edits.values() {
                for (&id, &stats) in rows.range(..ACTIVE_FIRST) {
                    edits.extend(
                        history
                            .patches(id, stats)?
                            .map(|(offset, before, after)| Patch::bytes(offset, [before], [after])),
                    );
                }
            }
        }
        for (&id, changes) in &self.suspension_edits {
            for record in &self.player(id)?.suspensions {
                let Some(&after) = changes.get(&record.id) else {
                    continue;
                };
                if record.by_matches {
                    edits.push(Patch::bytes(
                        record.offset,
                        [record.total as u8],
                        [after as u8],
                    ));
                } else {
                    edits.push(Patch::bytes(
                        record.offset + 2,
                        record.total.to_le_bytes(),
                        after.to_le_bytes(),
                    ));
                }
            }
        }
        for (&id, &after) in &self.contract_edits {
            let contract = self
                .player(id)?
                .contracts
                .primary
                .ok_or_else(|| invalid("Contrato indisponível para exportação."))?;
            let terms = contract
                .terms
                .ok_or_else(|| invalid("Termos do contrato indisponíveis para exportação."))?;
            edits.push(Patch::bytes(
                contract.offset + TERMS_OFFSET,
                terms.raw,
                after,
            ));
        }
        for (&id, &after) in &self.loan_edits {
            let loan = self
                .player(id)?
                .contracts
                .loan
                .ok_or_else(|| invalid("Empréstimo indisponível para exportação."))?;
            let period = loan
                .loan_period
                .ok_or_else(|| invalid("Prazo do empréstimo indisponível para exportação."))?;
            edits.push(Patch::bytes(
                loan.offset + LOAN_END_OFFSET,
                period.original_end,
                after.end.encode(),
            ));
            if after.recall {
                edits.push(Patch::bytes(
                    loan.offset + CONTRACT_FLAGS_OFFSET,
                    [loan.flags],
                    [loan.early_return_flags()],
                ));
            }
        }
        for (&id, &after) in &self.squad_edits {
            let player = self.player(id)?;
            let before = self.squad_state(player);
            if before.morale != after.morale {
                let offset = player.offset + MORALE_OFFSET - PLAYER_ABILITIES_OFFSET as u64;
                edits.push(Patch::bytes(offset, [before.morale], [after.morale]));
            }
            if let Some(record) = player.fitness {
                if let (Some(injury), Some(recovery)) = (record.injury, after.injury)
                    && recovery != injury.recovery
                {
                    edits.push(Patch::bytes(
                        injury.offset + INJURY_DAYS_OFFSET,
                        injury.days_bytes(injury.recovery)?,
                        injury.days_bytes(recovery)?,
                    ));
                }
                for ((offset, before), after) in FITNESS_OFFSETS
                    .into_iter()
                    .zip(record.values)
                    .zip([after.fitness, after.match_fitness])
                {
                    if let Some(after) = after.filter(|&after| after != before) {
                        edits.push(Patch::bytes(
                            record.offset + offset,
                            before.to_le_bytes(),
                            after.to_le_bytes(),
                        ));
                    }
                }
            }
            if let Some(contract) = player.contracts.current
                && let Some(number) = after
                    .shirt_number
                    .filter(|&number| Some(number) != before.shirt_number)
            {
                edits.push(Patch::bytes(
                    contract.offset + SHIRT_OFFSET,
                    [contract.shirt as u8],
                    [contract.number_byte(number)],
                ));
            }
            if let Some(contract) = player.contracts.primary {
                if let Some(status) = after
                    .transfer_status
                    .filter(|&status| Some(status) != before.transfer_status)
                {
                    edits.push(Patch::bytes(
                        contract.offset + TRANSFER_OFFSET,
                        [contract.transfer],
                        [(contract.transfer & !3) | status],
                    ));
                }
                if let Some(role) = after
                    .squad_status
                    .filter(|&role| Some(role) != before.squad_status)
                {
                    edits.push(Patch::bytes(
                        contract.offset + ROLE_OFFSET,
                        [contract.role],
                        [(contract.role & !0x70) | (role << 4)],
                    ));
                }
            }
        }
        for (&id, changes) in &self.attribute_edits {
            let player = self.player(id)?;
            let player_start = player
                .offset
                .checked_sub(PLAYER_ABILITIES_OFFSET as u64)
                .ok_or_else(|| invalid("Posição de jogador fora dos limites do save."))?;
            for (&index, &after) in changes {
                let field = FIELDS[index];
                let offset = field.offset(player_start, player.staff_offset)?;
                let before = field.raw(&player.attributes);
                let patch = if field.is_reputation() {
                    Patch::bytes(
                        offset,
                        (before as u16).to_le_bytes(),
                        (after as u16).to_le_bytes(),
                    )
                } else {
                    Patch::bytes(offset, [before as u8], [after as u8])
                };
                edits.push(patch);
            }
        }
        for (&id, edit) in &self.identity_edits {
            let player = self.player(id)?;
            let position = |offset: usize| {
                player
                    .staff_offset
                    .checked_add(offset as u64)
                    .ok_or_else(|| invalid("Posição de identidade fora dos limites do save."))
            };
            if edit.birth != player.birth {
                edits.push(Patch::bytes(
                    position(BIRTH_OFFSET)?,
                    player.birth,
                    edit.birth,
                ));
            }
            for (field, &offset) in NATION_OFFSETS.iter().enumerate() {
                if edit.nations[field] != player.nations[field] {
                    edits.push(Patch::number(
                        position(offset)?,
                        player.nations[field] as u32,
                        edit.nations[field] as u32,
                    ));
                }
            }
        }
        for (&id, record) in &self.international_edits {
            let player = self.player(id)?;
            if let Some(value) = record.primary_only
                && Some(value) != player.international.primary_only
            {
                let patch = self
                    .national_teams
                    .as_ref()
                    .and_then(|teams| teams.eligibility_patch(player.staff_id, value))
                    .ok_or_else(|| {
                        invalid("O registro de elegibilidade está indisponível para exportação.")
                    })?;
                edits.push(patch);
            }
            let before = [player.international.caps, player.international.goals];
            let after = [record.caps, record.goals];
            let position = player
                .staff_offset
                .checked_add(INTERNATIONAL_OFFSET as u64)
                .ok_or_else(|| {
                    invalid("Posição do registro internacional fora dos limites do save.")
                })?;
            for (index, (&before, &after)) in before.iter().zip(&after).enumerate() {
                if before != after {
                    edits.push(Patch::bytes(position + index as u64, [before], [after]));
                }
            }
        }
        for (&id, lists) in &self.preference_edits {
            let preference_id = self.player(id)?.preference_id;
            let record = &self.preferences[&preference_id];
            for (list, slots) in lists.iter().enumerate() {
                for (slot, &after) in slots.iter().enumerate() {
                    let before = record.lists[list][slot];
                    if before != after {
                        let offset = record
                            .offset
                            .checked_add(field_offset(list, slot) as u64)
                            .ok_or_else(|| {
                                invalid("Posição de preferência fora dos limites do save.")
                            })?;
                        edits.push(Patch::number(offset, before as u32, after as u32));
                    }
                }
            }
        }
        let mut new_names: [Vec<[u8; NAME_SIZE]>; 3] = std::array::from_fn(|_| Vec::new());
        for (&id, changes) in &self.name_edits {
            let player = self.player(id)?;
            for (field, &offset) in STAFF_NAME_OFFSETS.iter().enumerate() {
                let Some(edit) = &changes[field] else {
                    continue;
                };
                let before = player.name_ids[field];
                let after = match edit {
                    NameEdit::Reference(id) => *id,
                    NameEdit::New(name) => {
                        let table = &self.names[field];
                        let id = table
                            .texts
                            .len()
                            .checked_add(new_names[field].len())
                            .and_then(|count| i32::try_from(count).ok())
                            .ok_or_else(|| {
                                invalid("A tabela de nomes excede o limite de registros.")
                            })?;
                        let country = table.countries.get(before as usize).copied().unwrap_or(-2);
                        new_names[field].push(new_name_row(name, id, country));
                        id
                    }
                };
                let position = player
                    .staff_offset
                    .checked_add(offset as u64)
                    .ok_or_else(|| invalid("Posição de nome fora dos limites do save."))?;
                edits.push(Patch::number(position, before as u32, after as u32));
            }
        }
        let mut length = self.length;
        if let Some(teams) = &self.national_teams {
            length = teams.write_club_counts(
                &mut self.source,
                &mut output,
                length,
                call_ups.club_counts,
                &mut edits,
            )?;
        }
        if let Some(active) = &self.active_stats {
            length = active.export(
                &mut self.source,
                &mut output,
                length,
                &self.history_edits,
                &league_totals,
                &mut edits,
            )?;
        }
        for (growth, rows) in self.name_growth.into_iter().zip(new_names) {
            if rows.is_empty() {
                continue;
            }
            let growth = growth
                .ok_or_else(|| invalid("Este save não permite ampliar a tabela de nomes."))?;
            length = extend_name_table(
                &mut self.source,
                &mut output,
                length,
                growth,
                &rows,
                &mut edits,
            )?;
        }
        let loans = self.build_new_loans(&mut edits)?;
        let mut deals: Vec<_> = self.transfer_edits.values().copied().collect();
        deals.sort_unstable_by_key(|deal| deal.owner);
        let mut club_info_position = None;
        if !self.release_edits.is_empty() || !deals.is_empty() {
            let releases = self
                .release_edits
                .iter()
                .map(|(&id, &amount)| (self.players[self.player_lookup[&id]].staff_id, amount))
                .collect();
            let (queue, layout) = self.release_queue.as_ref().unwrap();
            let (block, position) = queue.rewrite(
                &mut self.source,
                &mut output,
                *layout,
                length,
                TransferBatch {
                    deals: &deals,
                    releases: &releases,
                },
            )?;
            club_info_position = Some(position);
            edits.extend([
                Patch::number(
                    queue.entry_offset,
                    queue.block.offset as u32,
                    block.offset as u32,
                ),
                Patch::number(
                    queue.entry_offset + 4,
                    queue.block.size as u32,
                    block.size as u32,
                ),
            ]);
            length = block.offset + block.size;
        }
        if !deals.is_empty() || !loans.is_empty() {
            let (queue, _) = self.release_queue.as_ref().unwrap();
            let position = club_info_position.unwrap_or(queue.club_info_position);
            let mut counts = BTreeMap::new();
            for loan in self.new_loan_edits.values() {
                let club = self.club(loan.destination).unwrap();
                if self.english_loan_club(club) {
                    *counts.entry(club.id).or_insert(0) += 1;
                }
            }
            for (club, count) in counts {
                let (relative, before, after) =
                    self.english_loan_count_change(self.club(club).unwrap(), count)?;
                edits.push(Patch::bytes(position + relative, [before], [after]));
            }
            let offers = self.accepted_offers.as_ref().unwrap();
            let expanded = offers.extend(
                &mut self.source,
                &mut output,
                length,
                queue.first_new_slot(),
                &deals,
                &loans,
            )?;
            // The relocated active table keeps every original row at its relative offset.
            for edit in &mut edits {
                if (offers.block.offset..offers.block.offset + offers.block.size)
                    .contains(&edit.offset)
                {
                    edit.offset = expanded.offset + (edit.offset - offers.block.offset);
                }
            }
            edits.extend([
                Patch::number(
                    offers.entry_offset,
                    offers.block.offset as u32,
                    expanded.offset as u32,
                ),
                Patch::number(
                    offers.entry_offset + 4,
                    offers.block.size as u32,
                    expanded.size as u32,
                ),
            ]);
            length = expanded.offset + expanded.size;
        }
        edits.sort_unstable_by_key(|edit| edit.offset);
        let mut buffer = vec![
            0;
            edits
                .iter()
                .map(|edit| edit.before.len())
                .max()
                .unwrap_or(0)
        ];
        for edit in &edits {
            output.seek(SeekFrom::Start(edit.offset))?;
            let original = &mut buffer[..edit.before.len()];
            output.read_exact(original)?;
            if original != edit.before.as_ref() {
                return Err(invalid(
                    "Os dados de origem mudaram. Abra o save novamente.",
                ));
            }
            output.seek(SeekFrom::Start(edit.offset))?;
            output.write_all(&edit.after)?;
        }
        output.seek(SeekFrom::Start(0))?;
        let index = Index::read(BufReader::new(&mut output), length)?;
        if let Some(active) = &self.active_stats {
            active.verify(&mut output, &index, &self.history_edits, &league_totals)?;
        }
        for edit in edits {
            output.seek(SeekFrom::Start(edit.offset))?;
            let bytes = &mut buffer[..edit.after.len()];
            output.read_exact(bytes)?;
            if bytes != edit.after.as_ref() {
                return Err(invalid(
                    "A verificação da cópia falhou. Tente exportar novamente.",
                ));
            }
        }
        if !loans.is_empty() {
            let moves = self
                .new_loan_edits
                .keys()
                .map(|&id| self.loan_history(self.player(id)?, self.history_edits.get(&id)))
                .collect::<Result<Vec<_>>>()?;
            let original = self.active_stats.as_ref().unwrap();
            let active = ActiveStats::read(
                &mut output,
                index.block("player stats.dat")?,
                index.entry_offset("player stats.dat"),
                original.player_count(),
            )?
            .ok_or_else(|| invalid("A verificação das estatísticas do empréstimo falhou."))?;
            export_loan_history(&mut output, &index, &active, self.history.as_ref(), &moves)?;
        }
        output.sync_all()?;
        drop(output);
        // Publish the complete file with a filesystem operation that does not replace a destination.
        publish(&temporary.0, &destination).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                Error::DestinationExists
            } else {
                error.into()
            }
        })?;
        self.discard();
        Ok(())
    }
}

#[cfg(windows)]
fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }

    let wide = |path: &Path| -> io::Result<Vec<u16>> {
        let mut text: Vec<_> = path.as_os_str().encode_wide().collect();
        if text.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Caminho inválido",
            ));
        }
        text.push(0);
        Ok(text)
    };
    let source = wide(source)?;
    let destination = wide(destination)?;
    // Both paths are NUL-terminated and live for the call. Zero flags prevent replacement and copying.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    fs::hard_link(source, destination)
}

struct Temporary(PathBuf);

impl Temporary {
    fn create(directory: &Path) -> Result<(Self, File)> {
        loop {
            let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(".cm-save-{}-{sequence}.tmp", std::process::id()));
            match File::options()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => return Ok((Self(path), file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub(crate) fn visit_rows<const SIZE: usize>(
    input: &mut BufReader<File>,
    block: Block,
    mut visit: impl FnMut(u64, &[u8; SIZE]) -> Result<()>,
) -> Result<()> {
    if !block.size.is_multiple_of(SIZE as u64) {
        return Err(invalid(
            "Um bloco tem registros de tamanho incompatível com o CM 01/02.",
        ));
    }
    input.seek(SeekFrom::Start(block.offset))?;
    let mut row = [0; SIZE];
    for relative in (0..block.size).step_by(SIZE) {
        input.read_exact(&mut row)?;
        visit(block.offset + relative, &row)?;
    }
    Ok(())
}

fn read_preferences(
    input: &mut BufReader<File>,
    index: &Index,
) -> Result<HashMap<i32, PreferenceRecord>> {
    let Ok(block) = index.block("Preferences.dat") else {
        return Ok(HashMap::new());
    };
    if !block.size.is_multiple_of(RECORD_SIZE as u64) {
        return Ok(HashMap::new());
    }
    let mut records = HashMap::new();
    let mut duplicate_ids = HashSet::new();
    visit_rows::<RECORD_SIZE>(input, block, |offset, row| {
        let id = i32_at(row, 0);
        if id >= 0
            && records
                .insert(id, PreferenceRecord::from_row(offset, row))
                .is_some()
        {
            duplicate_ids.insert(id);
        }
        Ok(())
    })?;
    for id in duplicate_ids {
        records.remove(&id);
    }
    Ok(records)
}

fn read_english_loan_rules(
    input: &mut BufReader<File>,
    index: &Index,
) -> Result<Option<EnglishLoanRules>> {
    let Ok(block) = index.block("general.dat") else {
        return Ok(None);
    };
    let mut version = [0; 20];
    if SAVED_VERSION_OFFSET + version.len() as u64 > block.size {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + SAVED_VERSION_OFFSET))?;
    input.read_exact(&mut version)?;
    let Some(end) = version.iter().position(|&byte| byte == 0) else {
        return Ok(None);
    };
    let rules = match &version[..end] {
        b"3.9.68" => EnglishLoanRules {
            seasonal: 5,
            simultaneous: 2,
            restricted_division: english_premier_division(input, index)?,
        },
        b"26/27 V1.1" => EnglishLoanRules {
            seasonal: 9,
            simultaneous: 9,
            restricted_division: None,
        },
        _ => return Ok(None),
    };
    Ok(Some(rules))
}

fn read_current_date(input: &mut BufReader<File>, index: &Index) -> Result<Option<Date>> {
    let Ok(block) = index.block("general.dat") else {
        return Ok(None);
    };
    let mut date = [0; 8];
    if GAME_DATE_OFFSET + date.len() as u64 > block.size {
        return Ok(None);
    }
    let offset = block
        .offset
        .checked_add(GAME_DATE_OFFSET)
        .ok_or_else(|| invalid("Posição da data da carreira fora dos limites do save."))?;
    input.seek(SeekFrom::Start(offset))?;
    input.read_exact(&mut date)?;
    Ok(Date::decode(date))
}

fn read_countries(
    input: &mut BufReader<File>,
    index: &Index,
    current_date: Option<Date>,
) -> Result<Vec<Country>> {
    let Ok(block) = index.block("nation.dat") else {
        return Ok(Vec::new());
    };
    if !block.size.is_multiple_of(NATION_SIZE as u64) {
        return Ok(Vec::new());
    }
    let mut countries = Vec::new();
    let mut ids = HashSet::new();
    let mut counts = HashMap::new();
    let mut duplicate_id = false;
    let mut argentine_country = None;
    visit_rows::<NATION_SIZE>(input, block, |_, row| {
        let id = i32_at(row, 0);
        let label = latin1(&row[4..54]).trim().to_owned();
        if id >= 0 && !label.is_empty() {
            duplicate_id |= !ids.insert(id);
            *counts.entry(label.clone()).or_insert(0) += 1;
            let search = fold_search(&format!("{label} {}", latin1(&row[56..87])));
            let active_argentina = &row[83..86] == b"ARG" && matches!(row[284], 1 | 2);
            let english_loan_rules = matches!(&row[83..86], b"ENG" | b"ING");
            if active_argentina {
                argentine_country = Some(countries.len());
            }
            countries.push(Country {
                id,
                label,
                search,
                archive_year: archive_cutoff(row)
                    .zip(current_date)
                    .map(|(cutoff, date)| date.season_year(cutoff)),
                // Argentina's loan rule admits foreigners in the active league.
                admits_foreign_loans: active_argentina,
                english_loan_rules,
                english_work_permits: english_loan_rules && row[118] == 14,
                eu_nationality: row[127] == 2,
                swiss_nationality: &row[83..86] == b"SUI",
            });
        }
        Ok(())
    })?;
    if duplicate_id {
        return Ok(Vec::new());
    }
    if let Some((country, date)) = argentine_country.zip(current_date) {
        let country = &mut countries[country];
        country.archive_year =
            argentine_archive_year(input, index, country.id, date.season_year(0))?;
    }
    for country in &mut countries {
        if counts[&country.label] > 1 {
            country.label.push_str(&format!(" [#{}]", country.id));
        }
    }
    countries.sort_unstable_by(|a, b| a.search.cmp(&b.search).then(a.id.cmp(&b.id)));
    Ok(countries)
}

fn read_names(input: &mut BufReader<File>, index: &Index, name: &str) -> Result<NameTable> {
    let mut names = NameTable {
        texts: Vec::new(),
        countries: Vec::new(),
        indexed_rows: true,
    };
    visit_rows::<NAME_SIZE>(input, index.block(name)?, |_, row| {
        names.indexed_rows &= row[50] == 0 && u32_at(row, 51) as usize == names.texts.len();
        names.texts.push(latin1(&row[..50]));
        names.countries.push(i32_at(row, 55));
        Ok(())
    })?;
    Ok(names)
}

fn name_growth_for(
    input: &mut BufReader<File>,
    index: &Index,
    field: usize,
) -> Result<Option<NameGrowth>> {
    let Ok(database) = index.block("index.dat") else {
        return Ok(None);
    };
    let name = NAME_BLOCKS[field];
    let block = index.block(name)?;
    let mut descriptor = [0; 67];
    let start = NAME_DESCRIPTORS[field];
    if start + descriptor.len() as u64 > database.size {
        return Ok(None);
    }
    let offset = database.offset + start;
    input.seek(SeekFrom::Start(offset))?;
    input.read_exact(&mut descriptor)?;
    if latin1(&descriptor[..51]) != name
        || u64::from(u32_at(&descriptor, NAME_COUNT_OFFSET)) != block.size / NAME_SIZE as u64
    {
        return Ok(None);
    }
    Ok(Some(NameGrowth {
        block,
        entry_offset: index.entry_offset(name),
        count_offset: offset + NAME_COUNT_OFFSET as u64,
    }))
}

fn new_name_row(name: &str, id: i32, country: i32) -> [u8; NAME_SIZE] {
    let mut row = [0; NAME_SIZE];
    for (byte, ch) in row.iter_mut().zip(name.chars()) {
        *byte = ch as u8;
    }
    row[51..55].copy_from_slice(&id.to_le_bytes());
    row[55..59].copy_from_slice(&country.to_le_bytes());
    row[59] = 1;
    row
}

fn extend_name_table(
    source: &mut BufReader<File>,
    output: &mut File,
    original_length: u64,
    growth: NameGrowth,
    rows: &[[u8; NAME_SIZE]],
    edits: &mut Vec<Patch>,
) -> Result<u64> {
    let block = growth.block;
    let size = (rows.len() as u64)
        .checked_mul(NAME_SIZE as u64)
        .and_then(|extra| block.size.checked_add(extra))
        .and_then(|size| u32::try_from(size).ok())
        .ok_or_else(|| invalid("A tabela de nomes excede o tamanho suportado."))?;
    let offset = u32::try_from(original_length)
        .map_err(|_| invalid("A tabela de nomes ficaria fora do limite do índice."))?;
    source.seek(SeekFrom::Start(block.offset))?;
    output.seek(SeekFrom::Start(original_length))?;
    if io::copy(&mut source.take(block.size), output)? != block.size {
        return Err(invalid(
            "A tabela de nomes de origem mudou. Abra o save novamente.",
        ));
    }
    for row in rows {
        output.write_all(row)?;
    }
    output.seek(SeekFrom::Start(original_length + block.size))?;
    for row in rows {
        let mut actual = [0; NAME_SIZE];
        output.read_exact(&mut actual)?;
        if &actual != row {
            return Err(invalid(
                "A verificação dos novos nomes falhou. Tente exportar novamente.",
            ));
        }
    }
    let original_size = block.size as u32;
    edits.extend([
        Patch::number(growth.entry_offset, block.offset as u32, offset),
        Patch::number(growth.entry_offset + 4, original_size, size),
        Patch::number(
            growth.count_offset,
            original_size / NAME_SIZE as u32,
            size / NAME_SIZE as u32,
        ),
    ]);
    Ok(u64::from(offset) + u64::from(size))
}

fn name_at(names: &[String], index: i32) -> &str {
    names
        .get(index as usize)
        .map(|name| name.trim())
        .unwrap_or_default()
}

fn fold_search(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            _ => ch,
        })
        .collect()
}

fn matches_query(text: &str, query: &str) -> bool {
    query.split_whitespace().all(|word| text.contains(word))
}

fn page<T>(matches: impl Iterator<Item = T>, start: usize, limit: usize) -> Page<T> {
    let mut total = 0;
    let mut items = Vec::new();
    for (index, item) in matches.enumerate() {
        if index >= start && items.len() < limit {
            items.push(item);
        }
        total += 1;
    }
    Page { total, items }
}
