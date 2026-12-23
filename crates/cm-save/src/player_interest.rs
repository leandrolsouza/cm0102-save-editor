use super::{LINK_SIZE, STAFF_SIZE, Session};
use crate::{
    Block, Index, Result,
    club_calendar::{read_competition_form, read_league_interest},
    date::Date,
    i32_at, invalid, u32_at,
};
use std::{
    cmp::Ordering,
    io::{Read, Seek, SeekFrom},
};

#[path = "player_interest_season.rs"]
mod season;

const PLAYER_STATS_SIZE: u64 = 39;
const STATS_SUMMARY_SIZE: u64 = 36;
const LANGUAGE_SIZE: usize = 6;
const INTEREST_THRESHOLD: f64 = 3.15;

pub(super) fn read_fifa_rules(
    input: &mut (impl Read + Seek),
    index: &Index,
) -> Result<Option<bool>> {
    let Ok(block) = index.block("fifa_transfer_rules.zip") else {
        return Ok(None);
    };
    if block.size != 2 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset))?;
    let mut record = [0; 2];
    input.read_exact(&mut record)?;
    Ok(match record[0] {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    })
}

fn within_search_reputation(player: i16, club: i16) -> bool {
    i32::from(player) <= i32::from(club) + 5_000
}

fn passes_search_score(score: f64) -> bool {
    score >= INTEREST_THRESHOLD
}

#[derive(Clone, Copy)]
pub(super) enum InterestRules {
    Official3968,
    Restructures2627,
}

impl InterestRules {
    pub(super) fn for_save(profiles: &super::club_profile::ClubProfiles) -> Option<Self> {
        if profiles.uses_official_club_names() {
            Some(Self::Official3968)
        } else if profiles.uses_installation_club_names() {
            Some(Self::Restructures2627)
        } else {
            None
        }
    }
}

struct OpeningInputs {
    player_world_reputation: i16,
    destination_reputation: i16,
    has_player_nation: bool,
    has_destination_nation: bool,
    has_future_transfer: bool,
    loan_contract_index: i32,
    general_flags: u8,
}

impl Session {
    pub(super) fn recruitment_interest_rules(&self) -> Option<InterestRules> {
        self.current_date?;
        self.interest_fifa_rules?;
        self.interest_languages.as_ref()?;
        self.release_queue.as_ref()?;
        InterestRules::for_save(&self.club_profiles).filter(|rules| {
            matches!(rules, InterestRules::Official3968) || !self.club_links.is_empty()
        })
    }

    pub(super) fn matches_saved_interest(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
    ) -> Result<Option<bool>> {
        self.saved_recruitment_interest(player_id, destination, rules)
            .map(|score| score.map(passes_search_score))
    }

    fn saved_recruitment_interest(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
    ) -> Result<Option<f64>> {
        let Some(prefix) = self.saved_interest_before_contract(player_id, destination, rules)?
        else {
            return Ok(None);
        };
        if prefix == 0.0 {
            return Ok(Some(prefix));
        }
        let player = self.player(player_id)?;
        let has_unknown_origin_nation = player
            .contracts
            .primary
            .and_then(|contract| self.club(contract.club))
            .is_some_and(|club| {
                !self
                    .countries
                    .iter()
                    .any(|country| country.id == club.nation)
            });
        if has_unknown_origin_nation {
            return Ok(Some(prefix));
        }
        let Some(contract) = self.saved_moving_contract_factors(player_id, destination)? else {
            return Ok(None);
        };
        let Some(language) = self.saved_move_language(player_id, destination)? else {
            return Ok(None);
        };
        let Some(reputation) =
            self.saved_reputation_for_move_language(player_id, destination, rules)?
        else {
            return Ok(None);
        };
        let score = language.adjust(contract.adjust(prefix), reputation);
        let Some(score) = self.saved_score_before_wages(player_id, destination, score, rules)?
        else {
            return Ok(None);
        };
        self.saved_interest_after_wages(player_id, destination, score, rules)
    }

    fn saved_interest_after_wages(
        &mut self,
        player_id: i32,
        destination: i32,
        score: f64,
        rules: InterestRules,
    ) -> Result<Option<f64>> {
        if score < 1.75 {
            return Ok(Some(score));
        }
        let Some(maximum_wage) =
            self.saved_maximum_recruitment_wage(player_id, destination, rules)?
        else {
            return Ok(None);
        };
        let Some(default_wage) =
            self.saved_final_reference_wage(player_id, destination, rules, maximum_wage)?
        else {
            return Ok(None);
        };
        let player = self.player(player_id)?;
        let contract = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5);
        let current = if let Some(contract) = contract {
            let mut weekly = [0; 4];
            let mut flags = [0; 18];
            self.source.seek(SeekFrom::Start(contract.offset + 12))?;
            self.source.read_exact(&mut weekly)?;
            self.source.seek(SeekFrom::Start(contract.offset + 61))?;
            self.source.read_exact(&mut flags)?;
            Some(CurrentWage {
                weekly: i32::from_le_bytes(weekly),
                source_is_destination: contract.club == destination,
                contract_flags: u32_at(&flags, 8),
                transfer_listed_or_requested: flags[17] & 9 != 0,
                morale: flags[0] as i8,
                contract_sentiment: flags[7] as i8,
            })
        } else {
            None
        };
        Ok(Some(apply_wage_check(
            score,
            Some(WageOffer {
                default_wage: f64::from(default_wage),
                maximum_wage,
                current,
            }),
        )))
    }

    fn saved_interest_opening(
        &mut self,
        player_id: i32,
        destination_id: i32,
    ) -> Result<Option<OpeningInputs>> {
        let player = self.player(player_id)?;
        let Some(destination) = self.club(destination_id) else {
            return Ok(None);
        };
        let (Some(general_links), Some((offers, transfer_layout))) =
            (self.general_links, self.release_queue.as_ref())
        else {
            return Ok(None);
        };
        let Ok(staff) = u64::try_from(player.staff_id) else {
            return Ok(None);
        };
        if staff >= transfer_layout.staff
            || !player.editable
            || !destination.indexed
            || self.countries.is_empty()
        {
            return Ok(None);
        }
        let player_world_reputation =
            i16::from_le_bytes(player.attributes.player[4..6].try_into().unwrap());
        let has_nation = |id| self.countries.iter().any(|nation| nation.id == id);
        let source_contract_club = player.contracts.primary.map(|contract| contract.club);
        let has_future_transfer =
            offers.has_interest_agreement(player.staff_id, source_contract_club);
        let has_player_nation = has_nation(player.nations[0]);
        let has_destination_nation = has_nation(destination.nation);
        let reputation_offset = destination.offset + 128;
        let general_position = general_links + staff * LINK_SIZE as u64;
        let mut club_rating = [0; 2];
        self.source.seek(SeekFrom::Start(reputation_offset))?;
        self.source.read_exact(&mut club_rating)?;
        let mut links = [0; 12];
        self.source.seek(SeekFrom::Start(general_position))?;
        self.source.read_exact(&mut links)?;
        Ok(Some(OpeningInputs {
            player_world_reputation,
            destination_reputation: i16::from_le_bytes(club_rating),
            has_player_nation,
            has_destination_nation,
            has_future_transfer,
            loan_contract_index: i32_at(&links, 4),
            general_flags: links[11],
        }))
    }

    fn saved_interest_before_contract(
        &mut self,
        player_id: i32,
        destination_id: i32,
        rules: InterestRules,
    ) -> Result<Option<f64>> {
        let Some(opening) = self.saved_interest_opening(player_id, destination_id)? else {
            return Ok(None);
        };
        if !opening.can_evaluate(rules) {
            return Ok(Some(0.0));
        }
        let player = self.player(player_id)?;
        let (Some(destination), Some(today)) = (self.club(destination_id), self.current_date)
        else {
            return Ok(None);
        };
        let country = |id| self.countries.iter().find(|country| country.id == id);
        let Some(destination_country) = country(destination.nation) else {
            return Ok(None);
        };
        let native = player.nations.map(country);
        let primary = player.contracts.primary;
        let primary_club = primary.and_then(|contract| self.club(contract.club));
        if primary_club.is_some_and(|club| country(club.nation).is_none()) {
            return Ok(Some(3.5));
        }
        let contract = primary.filter(|contract| contract.flags & 0x3f != 5);
        let source = contract.and_then(|contract| self.club(contract.club));
        let age = player.birth[8] as i8;
        let loyalty = player.attributes.staff[3] as i8;
        if source.is_some_and(|club| club.id == destination_id) {
            // A renewal follows a separate path in the scoring routine.
            return Ok(None);
        }
        let shared_division = source
            .filter(|club| club.division >= 0 && club.division == destination.division)
            .map(|club| club.division);

        let preferences = self.preferences.get(&player.preference_id);
        if player.preference_id >= 0 && preferences.is_none() {
            return Ok(None);
        }
        let has_preference = |index: usize, target| {
            target >= 0 && preferences.is_some_and(|record| record.lists[index].contains(&target))
        };
        let source_id = source.map_or(-1, |club| club.id);
        let source_manager = source.map_or(-1, |club| club.manager);
        let source_country = source.and_then(|club| country(club.nation));
        let source_code = source_country.map(|country| country.code);
        let destination_code = destination_country.code;
        let primary_code = native[0].map(|country| country.code);
        let native_to_destination = player.nations[0] == destination_country.id;
        let source_favoured = has_preference(0, source_id)
            && contract.is_some_and(|c| c.transfer & 9 == 0 && c.scheduled_slot.is_none());
        let personality_sum = (player.attributes.staff[4] as i8)
            .wrapping_add(loyalty)
            .wrapping_add(player.attributes.staff[5] as i8);
        let mut clubs = ClubRelationship {
            paired_glasgow_clubs: source.is_some_and(|club| {
                in_glasgow_pair(&club.name) && in_glasgow_pair(&destination.name)
            }),
            balkans_multiplier: match (source_code, destination_code, primary_code) {
                (Some(code), dest, Some(native))
                    if &code == b"CRO" && &dest == b"YUG" && &native == b"CRO" =>
                {
                    0.05
                }
                (Some(code), dest, Some(native))
                    if &code == b"YUG" && &dest == b"CRO" && &native == b"YUG" =>
                {
                    0.1
                }
                _ => 1.0,
            },
            derby: source.is_some_and(|club| club.rivals.contains(&destination.id)),
            same_league_clash: false,
            destination_is_italian: &destination_code == b"ITA",
        };
        let managers = ManagerPreferences {
            likes_destination: has_preference(2, destination.manager),
            dislikes_destination: has_preference(3, destination.manager),
            likes_source: has_preference(2, source_manager),
            dislikes_source: has_preference(3, source_manager),
        };
        let dislikes_destination = has_preference(1, destination_id);
        let likes_destination = has_preference(0, destination_id);
        let dislikes_source = has_preference(1, source_id).then_some(personality_sum);
        let nation = |country: &super::Country| InterestNation {
            id: country.id,
            code: country.code,
        };
        let contract_start = primary
            .and_then(|current| current.terms)
            .and_then(|terms| Date::decode(terms.raw[25..33].try_into().unwrap()));
        let is_eu_or_primary_swiss = native
            .into_iter()
            .flatten()
            .any(|nation| nation.eu_nationality)
            || native[0].is_some_and(|nation| nation.swiss_nationality);
        if age < 16
            && counts_as_foreign(
                nation(destination_country),
                native.map(|country| country.map(nation)),
                true,
                is_eu_or_primary_swiss,
                contract_start,
            )
        {
            return Ok(Some(0.0));
        }

        let last_joined_offset = player.staff_offset + 62;
        let same_source_language = source_country.is_some_and(|country| {
            country.interest_language == destination_country.interest_language
        });
        let initial = match contract {
            Some(contract) => {
                let mut status = [0; 4];
                self.source.seek(SeekFrom::Start(contract.offset + 69))?;
                self.source.read_exact(&mut status)?;
                if same_source_language && u32_at(&status, 0) & 0x20 != 0 {
                    return Ok(Some(0.0));
                }
                if contract.scheduled_slot.is_some() {
                    let Some(end) = contract.ends_on else {
                        return Ok(None);
                    };
                    InitialStatus::ScheduledContract { end }
                } else {
                    InitialStatus::Contracted
                }
            }
            None => {
                let mut last_joined = [0; 8];
                self.source.seek(SeekFrom::Start(last_joined_offset))?;
                self.source.read_exact(&mut last_joined)?;
                let Some(last_joined) = Date::decode(last_joined) else {
                    return Ok(None);
                };
                InitialStatus::WithoutContractClub { last_joined }
            }
        };
        let score = apply_club_preferences(
            starting_score(today, initial),
            dislikes_destination,
            dislikes_source,
            source_favoured,
            likes_destination,
        );
        let score = if age > 34 && !native_to_destination {
            score * 0.75
        } else {
            score
        };
        if let Some(division) = shared_division
            && !clubs.paired_glasgow_clubs
            && clubs.balkans_multiplier == 1.0
        {
            let Some(clash) =
                self.saved_league_clash(division, [source_id, destination_id], rules)?
            else {
                return Ok(None);
            };
            clubs.same_league_clash = clash != LeagueClash::None;
        }
        Ok(Some(managers.adjust(clubs.adjust(score, loyalty))))
    }

    fn saved_league_clash(
        &mut self,
        division: i32,
        clubs: [i32; 2],
        rules: InterestRules,
    ) -> Result<Option<LeagueClash>> {
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Some(row) =
            indexed_interest_record::<107>(&mut self.source, &index, "club_comp.dat", division)?
        else {
            return Ok(None);
        };
        let Some(competition) = read_league_interest(
            &mut self.source,
            &index,
            division,
            competition_record_name(&row),
            clubs,
        )?
        else {
            return Ok(None);
        };
        let base_exclusion = ["Reserve", "'B' International", "Under 21 International"];
        let official_exclusion = [
            "Spanish Lower Division",
            "French CFA",
            "French Lower Division",
        ];
        let excludes = |names: &[&str]| {
            names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&competition.name))
        };
        if !competition.ordinary_league
            || excludes(&base_exclusion)
            || (matches!(rules, InterestRules::Official3968) && excludes(&official_exclusion))
        {
            return Ok(Some(LeagueClash::None));
        }
        let [first, second] = competition.rows.each_ref().map(LeagueRanks::from_stats_row);
        Ok(Some(league_clash(
            &first,
            &second,
            competition.club_count,
            competition.automatic_promotion,
            competition.direct_promotion,
            competition.playoff_promotion,
        )))
    }

    fn saved_moving_contract_factors(
        &mut self,
        player_id: i32,
        destination_id: i32,
    ) -> Result<Option<MovingContractFactors>> {
        let player = self.player(player_id)?;
        let (Some(destination), Some(today)) = (self.club(destination_id), self.current_date)
        else {
            return Ok(None);
        };
        let Ok(staff) = u64::try_from(player.staff_id) else {
            return Ok(None);
        };
        if self.human_staff_range.is_empty() || staff >= self.human_staff_range.start {
            return Ok(None);
        }
        let Some(staff_start) = player.staff_offset.checked_sub(staff * STAFF_SIZE as u64) else {
            return Ok(None);
        };
        let club_manager_offset = |manager, field| {
            let ordinal = u64::try_from(manager).ok()?;
            (ordinal < self.human_staff_range.end && self.person(manager).is_some())
                .then_some(staff_start + ordinal * STAFF_SIZE as u64 + field)
        };
        let destination_manager = self
            .managed_clubs()
            .any(|club| club.id == destination_id)
            .then(|| club_manager_offset(destination.manager, 89))
            .flatten();
        let source_contract = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5);
        let source = source_contract.and_then(|contract| self.club(contract.club));
        let source_manager = source.and_then(|club| club_manager_offset(club.manager, 62));
        let age = player.birth[8] as i8;
        let capped_international = player.international.caps != 0;
        let status_player = SquadStatusPlayer {
            age,
            ambition: player.attributes.staff[1] as i8,
            loyalty: player.attributes.staff[3] as i8,
            current_reputation: i16::from_le_bytes(
                player.attributes.player[2..4].try_into().unwrap(),
            ),
            world_reputation: i16::from_le_bytes(
                player.attributes.player[4..6].try_into().unwrap(),
            ),
        };
        let mut result = MovingContractFactors {
            contract_sentiment: None,
            destination_manager_loyalty: None,
            current_role: 7,
            contract_move_flag: false,
            player_age: age,
            capped_international,
        };
        if let Some(offset) = destination_manager {
            let mut loyalty = [0];
            self.source.seek(SeekFrom::Start(offset))?;
            self.source.read_exact(&mut loyalty)?;
            result.destination_manager_loyalty = Some(loyalty[0] as i8);
        }
        if let Some(contract) = source_contract {
            let mut record = [0; 9];
            self.source.seek(SeekFrom::Start(contract.offset + 61))?;
            self.source.read_exact(&mut record)?;
            result.contract_sentiment = Some(record[7] as i8);
            result.contract_move_flag = record[8] & 0x10 != 0;
            let manager_established = if let Some(offset) = source_manager {
                let mut joined = [0; 8];
                self.source.seek(SeekFrom::Start(offset))?;
                self.source.read_exact(&mut joined)?;
                Date::decode(joined).is_some_and(|date| today.days_since(date) > 150)
            } else {
                false
            };
            let role = if manager_established {
                deserved_squad_status(
                    status_player,
                    Some(SquadStatusContract {
                        kind: contract.flags,
                        role_and_language: contract.role,
                        morale: record[0] as i8,
                    }),
                )
            } else {
                contract.role >> 4
            };
            result.current_role = if contract.transfer & 8 != 0 {
                match role {
                    1 => 3,
                    2 | 3 => 4,
                    _ => 7,
                }
            } else {
                role
            };
        }
        Ok(Some(result))
    }

    fn saved_transfer_tenure(
        &mut self,
        player_id: i32,
        destination: i32,
        score: f64,
    ) -> Result<Option<TransferTenure>> {
        let player = self.player(player_id)?;
        let (Some(destination), Some(today)) = (self.club(destination), self.current_date) else {
            return Ok(None);
        };
        let destination_offset = destination.offset;
        let loyalty = player.attributes.staff[3] as i8;
        let staff_offset = player.staff_offset;
        let source = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5)
            .and_then(|contract| self.club(contract.club).map(|club| (club, contract)));
        let Some((source, contract)) = source else {
            return Ok(Some(TransferTenure::for_free_agent(score)));
        };
        if source.id == destination.id {
            return Ok(None);
        }
        let human_source =
            u64::try_from(source.manager).is_ok_and(|id| self.human_staff_range.contains(&id));
        let source_offset = source.offset;
        let mut record = [0; 10];
        self.source.seek(SeekFrom::Start(contract.offset + 69))?;
        self.source.read_exact(&mut record)?;
        let mut last_joined = [0; 8];
        self.source.seek(SeekFrom::Start(staff_offset + 62))?;
        self.source.read_exact(&mut last_joined)?;
        let listed = record[9] & 1 != 0;
        let release = record[9] & 2 != 0;
        let special_contract = record[4] != 0;
        let mut status = [0; 1];
        self.source.seek(SeekFrom::Start(staff_offset + 61))?;
        self.source.read_exact(&mut status)?;
        let sale_bonus = if special_contract || (listed && (human_source || status[0] != 15)) {
            let mut reputation = [0; 2];
            self.source.seek(SeekFrom::Start(source_offset + 128))?;
            self.source.read_exact(&mut reputation)?;
            let source = i16::from_le_bytes(reputation);
            self.source
                .seek(SeekFrom::Start(destination_offset + 128))?;
            self.source.read_exact(&mut reputation)?;
            let target = i16::from_le_bytes(reputation);
            Some(target > 6_750 || target > source)
        } else {
            None
        };
        if listed || release || record[9] & 8 != 0 || special_contract {
            return Ok(Some(TransferTenure::for_listed_player(score, sale_bonus)));
        }
        let Some(joined) = Date::decode(last_joined) else {
            return Ok(None);
        };
        let days = interest_game_day(today) - interest_game_day(joined);
        Ok(Some(TransferTenure::for_contracted_player(
            score,
            sale_bonus,
            days,
            loyalty,
            u32_at(&record, 0),
        )))
    }

    fn saved_destination_reputation(
        &mut self,
        club_id: i32,
    ) -> Result<Option<DestinationReputation>> {
        let Some(club) = self.club(club_id) else {
            return Ok(None);
        };
        let Some(country) = self
            .countries
            .iter()
            .find(|country| country.id == club.nation)
        else {
            return Ok(None);
        };
        let economic_band = country.interest_economic_band;
        let stadium = club.stadiums[0];
        let division = club.division;
        let offset = club.offset;
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let stadium_record =
            indexed_interest_record::<78>(&mut self.source, &index, "stadium.dat", stadium)?;
        let city = stadium_record.map_or(-1, |stadium| i32_at(&stadium, 56));
        let city_rating =
            indexed_interest_record::<56>(&mut self.source, &index, "city.dat", city)?
                .map(|row| row[51] as i8);
        let league_reputation =
            indexed_interest_record::<107>(&mut self.source, &index, "club_comp.dat", division)?
                .map(|row| i16::from_le_bytes([row[105], row[106]]));
        let mut bytes = [0; 15];
        self.source.seek(SeekFrom::Start(offset + 115))?;
        self.source.read_exact(&mut bytes)?;
        Ok(Some(DestinationReputation::new(
            i16::from_le_bytes(bytes[13..15].try_into().unwrap()),
            i32_at(&bytes, 0),
            city_rating,
            league_reputation,
            economic_band,
        )))
    }

    fn saved_manager_reference_for_player(
        &mut self,
        player_id: i32,
        destination_id: i32,
    ) -> Result<Option<i16>> {
        let player = self.player(player_id)?;
        let Some(destination) = self.club(destination_id) else {
            return Ok(None);
        };
        let current_nation = player
            .club_id
            .and_then(|id| self.club(id))
            .map(|club| club.nation);
        let player_nationalities = player.nations;
        let contract_start = player
            .contracts
            .primary
            .and_then(|contract| contract.terms)
            .and_then(|terms| Date::decode(terms.raw[25..33].try_into().unwrap()));
        let manager_id = destination.manager;
        if manager_id == -1 {
            return Ok(Some(0));
        }
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Some(manager) = indexed_interest_record::<STAFF_SIZE>(
            &mut self.source,
            &index,
            "staff.dat",
            manager_id,
        )?
        else {
            return Ok(None);
        };
        let manager_club = i32_at(&manager, 57);
        let manager_club_nation = self.club(manager_club).map(|club| club.nation);
        let manager_nation = i32_at(&manager, 26);
        let nonplayer_id = i32_at(&manager, 105);
        if nonplayer_id == -1 {
            return Ok(Some(0));
        }
        let Some(nonplayer) =
            indexed_interest_record::<68>(&mut self.source, &index, "nonplayer.dat", nonplayer_id)?
        else {
            return Ok(None);
        };
        let reputation = |offset| i16::from_le_bytes([nonplayer[offset], nonplayer[offset + 1]]);
        let country = |id| self.countries.iter().find(|country| country.id == id);
        let to_nation = |country: &super::Country| InterestNation {
            id: country.id,
            code: country.code,
        };
        let nations = player_nationalities.map(country);
        let eu_or_primary_swiss = nations
            .iter()
            .flatten()
            .any(|country| country.eu_nationality)
            || nations[0].is_some_and(|country| country.swiss_nationality);
        let is_local = |nation| {
            country(nation).is_some_and(|nation| {
                !counts_as_foreign(
                    to_nation(nation),
                    nations.map(|country| country.map(to_nation)),
                    true,
                    eu_or_primary_swiss,
                    contract_start,
                )
            })
        };
        let reference = if manager_club_nation.is_some() && manager_club_nation == current_nation {
            reputation(10)
        } else if manager_nation == player_nationalities[0] || is_local(manager_nation) {
            reputation(8)
        } else if manager_club_nation.is_some_and(is_local) {
            reputation(8) / 2 + reputation(12) / 2
        } else if u64::try_from(manager_id).is_ok_and(|id| self.human_staff_range.contains(&id)) {
            reputation(12)
        } else {
            return Ok(None);
        };
        let Some(club_staff) =
            read_club_staff_reputation(&mut self.source, &index, destination_id)?
        else {
            return Ok(None);
        };
        Ok(Some(destination_manager_reputation(
            reference,
            Some(club_staff),
        )))
    }

    fn saved_club_reputation_with_wealth(
        &mut self,
        destination: i32,
        economy: i8,
        rules: InterestRules,
    ) -> Result<Option<i16>> {
        let Some(finance) = self.saved_interest_finances(destination)? else {
            return Ok(None);
        };
        let Some((queue, _)) = &self.release_queue else {
            return Ok(None);
        };
        let Some(scouted) = queue.scouted_club_reputation(&mut self.source, destination)? else {
            return Ok(None);
        };
        let band = wage_wealth_band(finance.balance, finance.reputation, false, rules);
        Ok(Some(weighted_club_reputation(
            finance.reputation,
            economy,
            Some(band),
            scouted,
        )))
    }

    fn saved_reputation_for_move_language(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
    ) -> Result<Option<i16>> {
        let Some(destination_reputation) = self.saved_destination_reputation(destination)? else {
            return Ok(None);
        };
        let division = destination_reputation.division as i16;
        let Some(form) = self.saved_destination_form(destination, division)? else {
            return Ok(None);
        };
        let Some(manager) = self.saved_manager_reference_for_player(player_id, destination)? else {
            return Ok(None);
        };
        let Some(club) = self.saved_club_reputation_with_wealth(
            destination,
            destination_reputation.economy as i8,
            rules,
        )?
        else {
            return Ok(None);
        };
        let Some(club_type) = self.saved_interest_club_type(destination)? else {
            return Ok(None);
        };
        let player = self.player(player_id)?;
        let capped = player.international.caps > 0;
        let (weights, move_flag) = self.saved_move_weights(player_id)?;
        let reputation = weights.combine(
            form,
            division,
            destination_reputation.city as i16,
            club,
            manager,
        );
        Ok(Some(scale_language_reputation(
            reputation, club_type, move_flag, capped,
        )))
    }

    fn saved_move_weights(&mut self, player_id: i32) -> Result<(DestinationWeights, bool)> {
        let player = self.player(player_id)?;
        let ambition = player.attributes.staff[1] as i8;
        let professionalism = player.attributes.staff[5] as i8;
        let contract = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5);
        let contract_flags = if let Some(contract) = contract {
            let mut flags = [0; 4];
            self.source.seek(SeekFrom::Start(contract.offset + 69))?;
            self.source.read_exact(&mut flags)?;
            u32::from_le_bytes(flags)
        } else {
            0
        };
        Ok((
            DestinationWeights::for_search(ambition, professionalism, contract_flags),
            contract_flags & 0x10 != 0,
        ))
    }

    fn saved_interest_club_type(&mut self, club: i32) -> Result<Option<u8>> {
        let Some(club) = self.club(club) else {
            return Ok(None);
        };
        self.source.seek(SeekFrom::Start(club.offset + 100))?;
        let mut club_type = [0; 1];
        self.source.read_exact(&mut club_type)?;
        Ok(Some(club_type[0]))
    }

    fn saved_origin_language_reputation(
        &mut self,
        player_id: i32,
        rules: InterestRules,
    ) -> Result<Option<OriginLanguageReputation>> {
        let player = self.player(player_id)?;
        let [home, current, world] = [0, 2, 4].map(|offset| {
            let fields = &player.attributes.player;
            i32::from(i16::from_le_bytes([fields[offset], fields[offset + 1]]))
        });
        let contract = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5);
        let Some((origin, contract)) =
            contract.and_then(|record| self.club(record.club).map(|club| (club, record)))
        else {
            let reputation = ((home + current + world) / 3) as i16;
            return Ok(Some(OriginLanguageReputation {
                club: None,
                reputation: expand_move_reputation(reputation),
            }));
        };
        let club_id = origin.id;
        let manager = origin.manager;
        let capped = player.international.caps > 0;
        let source_is_senior_for_player = player.club_id.is_some_and(|id| {
            self.linked_team(id)
                .is_some_and(|team| !team.is_senior && team.partner == club_id)
        });
        let staff_offset = player.staff_offset;
        let human_manager =
            u64::try_from(manager).is_ok_and(|id| self.human_staff_range.contains(&id));
        let Some(ratings) = self.saved_destination_reputation(club_id)? else {
            return Ok(None);
        };
        let division = ratings.division as i16;
        let Some(form) = self.saved_destination_form(club_id, division)? else {
            return Ok(None);
        };
        let Some(club_type) = self.saved_interest_club_type(club_id)? else {
            return Ok(None);
        };
        let mut status = [0; 1];
        self.source.seek(SeekFrom::Start(staff_offset + 61))?;
        self.source.read_exact(&mut status)?;
        let listed = contract.transfer & 1 != 0 && (human_manager || status[0] != 15);
        let (weights, move_flag) = self.saved_move_weights(player_id)?;
        let mut flags = [0; 4];
        self.source.seek(SeekFrom::Start(contract.offset + 69))?;
        self.source.read_exact(&mut flags)?;
        let economy = if u32::from_le_bytes(flags) == 0 {
            ratings.economy as i8
        } else {
            0
        };
        let Some(club_rating) = self.saved_club_reputation_with_wealth(club_id, economy, rules)?
        else {
            return Ok(None);
        };
        let Some(manager_rating) =
            self.saved_origin_manager_reputation(club_id, manager, division)?
        else {
            return Ok(None);
        };
        let mut weighted = weights.combine(
            form,
            division,
            ratings.city as i16,
            club_rating,
            manager_rating,
        );
        if listed {
            weighted = (f64::from(weighted) * 0.9) as i16;
        }
        let mut professional =
            adjust_move_reputation_for_club_type(weighted, club_type, move_flag, capped);
        if source_is_senior_for_player {
            professional = (f64::from(professional) * 0.7) as i16;
        }
        Ok(Some(OriginLanguageReputation {
            club: Some(club_id),
            reputation: expand_move_reputation(professional),
        }))
    }

    fn saved_origin_manager_reputation(
        &mut self,
        club: i32,
        manager: i32,
        division: i16,
    ) -> Result<Option<i16>> {
        let without_manager = || Some((f64::from(division) * 0.75) as i16);
        if manager == -1 {
            return Ok(without_manager());
        }
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Some(manager) =
            indexed_interest_record::<STAFF_SIZE>(&mut self.source, &index, "staff.dat", manager)?
        else {
            return Ok(None);
        };
        let nonplayer = i32_at(&manager, 105);
        if nonplayer == -1 {
            return Ok(without_manager());
        }
        let Some(nonplayer) =
            indexed_interest_record::<68>(&mut self.source, &index, "nonplayer.dat", nonplayer)?
        else {
            return Ok(None);
        };
        let current = i16::from_le_bytes([nonplayer[10], nonplayer[11]]);
        let Some(confidence) = read_club_staff_reputation(&mut self.source, &index, club)? else {
            return Ok(None);
        };
        Ok(Some(destination_manager_reputation(
            current,
            Some(confidence),
        )))
    }

    fn saved_score_before_wages(
        &mut self,
        player_id: i32,
        destination: i32,
        score_after_language: f64,
        rules: InterestRules,
    ) -> Result<Option<f64>> {
        let Some(restricted) =
            self.saved_youth_transfer_restricted(player_id, destination, rules)?
        else {
            return Ok(None);
        };
        if restricted {
            return Ok(Some(0.0));
        }
        let Some(origin) = self.saved_origin_language_reputation(player_id, rules)? else {
            return Ok(None);
        };
        let Some(mut tenure) =
            self.saved_transfer_tenure(player_id, destination, score_after_language)?
        else {
            return Ok(None);
        };
        if tenure.score == 0.0 {
            return Ok(Some(0.0));
        }
        let Some(reputation) =
            self.saved_reputation_for_move_language(player_id, destination, rules)?
        else {
            return Ok(None);
        };
        let player = self.player(player_id)?;
        let Some(club) = self.club(destination) else {
            return Ok(None);
        };
        let target_offset = club.offset;
        let target_country = club.nation;
        let target_division = club.division;
        let active_destination = player.club_id == Some(destination);
        let player_offset = player.offset;
        let primary_nation = player.nations[0];
        let player_reputations = [0, 2, 4].map(|offset| {
            let attributes = &player.attributes.player;
            i16::from_le_bytes([attributes[offset], attributes[offset + 1]])
        });
        let ambition = player.attributes.staff[1] as i8;
        let contract = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5);
        let mut flags = [0; 4];
        if let Some(contract) = contract {
            self.source.seek(SeekFrom::Start(contract.offset + 69))?;
            self.source.read_exact(&mut flags)?;
        }
        self.source.seek(SeekFrom::Start(target_offset + 128))?;
        let mut club_reputation = [0; 2];
        self.source.read_exact(&mut club_reputation)?;
        if let Some(source) = origin.club {
            let Some(language) = self.saved_move_language(player_id, source)? else {
                return Ok(None);
            };
            tenure.score /= language.factor(origin.reputation);
        } else {
            let Some(factor) = self.saved_free_agent_division_factor(
                target_division,
                active_destination.then_some(player_offset),
            )?
            else {
                return Ok(None);
            };
            tenure.score *= factor;
        }
        let comparison = MoveReputationComparison {
            destination: reputation,
            origin: origin.reputation,
            player_reputations,
            club_reputation: i16::from_le_bytes(club_reputation),
            ambition,
            contract_flags: u32::from_le_bytes(flags),
        };
        let score = comparison.adjust(tenure);
        let Some(source) = origin.club else {
            return Ok(Some(score * comparison.player_factor()));
        };
        let Some(source_country) = self.club(source).map(|club| club.nation) else {
            return Ok(None);
        };
        let continent = |id| {
            self.countries
                .iter()
                .find(|nation| nation.id == id)
                .map(|nation| nation.continent)
        };
        let (Some(source_area), Some(target_area), Some(player_area)) = (
            continent(source_country),
            continent(target_country),
            continent(primary_nation),
        ) else {
            return Ok(None);
        };
        let europe = self
            .countries
            .iter()
            .find(|nation| matches!(&nation.code, b"ENG" | b"ING"))
            .map(|nation| nation.continent);
        let leaves_europe = europe == Some(player_area)
            && europe != Some(target_area)
            && source_area != target_area;
        let Some(source_ratings) = self.saved_destination_reputation(source)? else {
            return Ok(None);
        };
        let Some(target_ratings) = self.saved_destination_reputation(destination)? else {
            return Ok(None);
        };
        let score = adjust_economic_move(
            score,
            &source_ratings,
            &target_ratings,
            source_area == target_area,
            leaves_europe,
        );
        Ok(Some(score * comparison.player_factor()))
    }

    fn saved_youth_transfer_restricted(
        &mut self,
        player_id: i32,
        destination_id: i32,
        rules: InterestRules,
    ) -> Result<Option<bool>> {
        let player = self.player(player_id)?;
        let Some(contract) = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5)
        else {
            return Ok(Some(false));
        };
        let (Some(source), Some(destination), Some(today)) = (
            self.club(contract.club),
            self.club(destination_id),
            self.current_date,
        ) else {
            return Ok(None);
        };
        let pressure = player.attributes.staff[4] as i8;
        let human_destination =
            u64::try_from(destination.manager).is_ok_and(|id| self.human_staff_range.contains(&id));
        let potential = player.abilities.pa;
        if source.id == destination.id
            || potential <= 130
            || player.birth[8] as i8 >= 26
            || (human_destination && pressure <= 15)
        {
            return Ok(Some(false));
        }
        let Some(nation) = self
            .countries
            .iter()
            .find(|nation| nation.id == source.nation)
        else {
            return Ok(None);
        };
        let (code, active) = (nation.code, nation.active_league);
        let source_offset = source.offset;
        self.source.seek(SeekFrom::Start(source_offset + 128))?;
        let mut reputation = [0; 2];
        self.source.read_exact(&mut reputation)?;
        if potential <= i16::from_le_bytes(reputation) / 60 {
            return Ok(Some(false));
        }
        let mut fields = [0; 13];
        self.source.seek(SeekFrom::Start(contract.offset + 61))?;
        self.source.read_exact(&mut fields)?;
        if fields[0] as i8 <= 0 || u32_at(&fields, 8) != 0 || fields[12] != 0 {
            return Ok(Some(false));
        }
        let Some(contract_end) = contract.ends_on else {
            return Ok(None);
        };
        let Some(year) = self.saved_interest_calendar_year()? else {
            return Ok(None);
        };
        Ok(Some(
            season::youth_season_window(code, active, today, year, rules)
                .is_some_and(|(_, end)| contract_end > end && end.days_since(today) < 150),
        ))
    }

    fn saved_interest_calendar_year(&mut self) -> Result<Option<i16>> {
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Ok(general) = index.block("general.dat") else {
            return Ok(None);
        };
        let calendar_offset = 3_965;
        if general.size < calendar_offset + 8 {
            return Ok(None);
        }
        self.source
            .seek(SeekFrom::Start(general.offset + calendar_offset))?;
        let mut calendar = [0; 8];
        self.source.read_exact(&mut calendar)?;
        Ok(Date::decode(calendar).map(Date::year))
    }

    fn saved_free_agent_division_factor(
        &mut self,
        division: i32,
        player_at_destination: Option<u64>,
    ) -> Result<Option<f64>> {
        if division < 0 {
            return Ok(Some(0.1));
        }
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Some(division) =
            indexed_interest_record::<107>(&mut self.source, &index, "club_comp.dat", division)?
        else {
            return Ok(None);
        };
        if competition_record_name(&division).eq_ignore_ascii_case(b"A Lower Division") {
            return Ok(Some(0.1));
        }
        if let Some(offset) = player_at_destination {
            self.source.seek(SeekFrom::Start(offset + 69))?;
            let mut field = [0; 1];
            self.source.read_exact(&mut field)?;
            if field[0] as i8 > 10 {
                return Ok(Some(f64::from(field[0] as i8) * 0.1));
            }
        }
        Ok(Some(1.0))
    }

    fn saved_destination_form(&mut self, destination: i32, division: i16) -> Result<Option<i16>> {
        let Some(competition) = self.saved_destination_competition(destination)? else {
            return Ok(None);
        };
        if competition < 0 {
            return Ok(Some(destination_form_reputation(division, None, None)));
        }
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let Some(row) =
            indexed_interest_record::<107>(&mut self.source, &index, "club_comp.dat", competition)?
        else {
            return Ok(None);
        };
        let name = competition_record_name(&row);
        let champions_league = [
            b"UEFA European Champions League".as_slice(),
            b"UEFA Champions League",
            b"European Champions Cup",
            b"Liga dos Campe\xf5es",
            b"Liga dos Campe\xf5es da UEFA",
        ]
        .iter()
        .any(|candidate| name.eq_ignore_ascii_case(candidate));
        let Some(standings) =
            read_competition_form(&mut self.source, &index, competition, name, destination)?
        else {
            return Ok(None);
        };
        let reputation = i16::from_le_bytes([row[105], row[106]]);
        Ok(Some(destination_form_reputation(
            division,
            Some((reputation, champions_league)),
            standings,
        )))
    }

    fn saved_move_language(
        &self,
        player_id: i32,
        destination: i32,
    ) -> Result<Option<MoveLanguage>> {
        let player = self.player(player_id)?;
        let Some(destination) = self.club(destination) else {
            return Ok(None);
        };
        let country = |id| self.countries.iter().find(|country| country.id == id);
        let (Some(primary), Some(target)) =
            (country(player.nations[0]), country(destination.nation))
        else {
            return Ok(None);
        };
        let player_age = player.birth[8] as i8;
        let player_staff_id = player.staff_id;
        let language = target.interest_language;
        let same_continent = primary.continent == target.continent;
        let native_languages = [
            Some(primary.interest_language),
            country(player.nations[1]).map(|nation| nation.interest_language),
        ];
        let active_club = player.club_id.and_then(|id| self.club(id));
        let matching_contract = [player.contracts.primary, player.contracts.loan]
            .into_iter()
            .flatten()
            .find(|contract| contract.club == destination.id);
        let contract_fluency = active_club
            .filter(|club| club.nation == destination.nation)
            .and(matching_contract)
            .map(|contract| contract.role);

        let Some(languages) = &self.interest_languages else {
            return Ok(None);
        };
        Ok(Some(MoveLanguage {
            fluency: languages.fluency(
                player_staff_id,
                language,
                Some(language),
                native_languages,
                contract_fluency,
            ),
            same_continent,
            age: player_age,
        }))
    }

    fn saved_destination_competition(&mut self, club_id: i32) -> Result<Option<i32>> {
        let Some(club) = self.club(club_id).filter(|club| club.indexed) else {
            return Ok(None);
        };
        let club_offset = club.offset;
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let mut fields = [0; 4];
        self.source.seek(SeekFrom::Start(club_offset + 475))?;
        self.source.read_exact(&mut fields)?;
        let active = i32::from_le_bytes(fields);
        if active >= 0 {
            let Some(competition) =
                indexed_interest_record::<107>(&mut self.source, &index, "club_comp.dat", active)?
            else {
                return Ok(None);
            };
            let name = competition_record_name(&competition);
            self.source.seek(SeekFrom::Start(club_offset + 128))?;
            let mut reputation = [0; 2];
            self.source.read_exact(&mut reputation)?;
            if !name.eq_ignore_ascii_case(b"Inter-toto Cup")
                || i16::from_le_bytes(reputation) < 5_000
            {
                return Ok(Some(active));
            }
        }
        read_fallback_competition(&mut self.source, &index, club_id)
    }

    fn saved_role_reference_wage(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
    ) -> Result<Option<f32>> {
        let Some(mut wage) = self.saved_normalized_reference_wage(player_id, destination)? else {
            return Ok(None);
        };
        let player = self.player(player_id)?;
        let Some(club) = self.club(destination) else {
            return Ok(None);
        };
        let Some(nation) = self
            .countries
            .iter()
            .find(|nation| nation.id == club.nation)
        else {
            return Ok(None);
        };
        let (code, active) = (nation.code, nation.active_league);
        let offset = club.offset;
        let age = player.birth[8] as i8;
        let contract = player.contracts.primary;
        let unattached = player.club_id.is_none();
        let staff_offset = player.staff_offset;
        let player_offset = player.offset;
        let determination = player.attributes.staff[2] as i8;
        let staff_id = player.staff_id;
        let capped = player.international.caps > 0;
        let mut club = [0; 30];
        self.source.seek(SeekFrom::Start(offset + 100))?;
        self.source.read_exact(&mut club)?;
        let reputation = i16::from_le_bytes([club[28], club[29]]);
        if unattached {
            let mut skips_decay = false;
            if age >= 33 && capped && staff_id % 15 != 0 && reputation <= 4_500 {
                let mut hidden = [0; 1];
                self.source.seek(SeekFrom::Start(player_offset + 68))?;
                self.source.read_exact(&mut hidden)?;
                skips_decay = i32::from(hidden[0] as i8) + i32::from(determination) <= 30;
            }
            if !skips_decay {
                let (Some(today), Some(year)) =
                    (self.current_date, self.saved_interest_calendar_year()?)
                else {
                    return Ok(None);
                };
                self.source.seek(SeekFrom::Start(staff_offset + 62))?;
                let mut joined = [0; 8];
                self.source.read_exact(&mut joined)?;
                let Some(joined) = Date::decode(joined) else {
                    return Ok(None);
                };
                let in_season =
                    season::youth_season_window(code, active, today, year, rules).is_some();
                wage = adjust_unattached_wage(wage, today.days_since(joined), in_season);
            }
        }
        let mut flags = [0; 4];
        if let Some(contract) = contract {
            self.source.seek(SeekFrom::Start(contract.offset + 69))?;
            self.source.read_exact(&mut flags)?;
        }
        let major_country = matches!(
            &code,
            b"ENG" | b"ING" | b"FRA" | b"GER" | b"ALE" | b"NED" | b"HOL" | b"ITA" | b"ESP" | b"ESC"
        );
        Ok(Some(adjust_key_player_wage(
            wage,
            age,
            club[0],
            reputation,
            major_country,
            u32::from_le_bytes(flags),
        )))
    }

    fn saved_final_reference_wage(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
        cap: i32,
    ) -> Result<Option<f32>> {
        let Some(mut wage) = self.saved_role_reference_wage(player_id, destination, rules)? else {
            return Ok(None);
        };
        let player = self.player(player_id)?;
        let Some(club) = self.club(destination) else {
            return Ok(None);
        };
        let Some(country) = self
            .countries
            .iter()
            .find(|country| country.id == club.nation)
        else {
            return Ok(None);
        };
        let (country_id, code, market) =
            (country.id, country.code, country.interest_transfer_class);
        let age = player.birth[8] as i8;
        let ambition = player.attributes.staff[1] as i8;
        let loyalty = player.attributes.staff[3] as i8;
        let current_nation = player
            .club_id
            .and_then(|id| self.club(id))
            .map(|club| club.nation);
        let primary_nation = player.nations[0];
        let current_reputation =
            i16::from_le_bytes([player.attributes.player[2], player.attributes.player[3]]);
        let roles = [10, 11, 12].map(|offset| player.attributes.player[offset]);
        let contract = player.contracts.primary;
        let origin = contract
            .filter(|contract| contract.flags & 0x3f != 5)
            .and_then(|contract| self.club(contract.club))
            .map(|club| club.id);
        let club_offset = club.offset;
        let division = club.division;
        let mut club = [0; 30];
        self.source.seek(SeekFrom::Start(club_offset + 100))?;
        self.source.read_exact(&mut club)?;
        let club_type = club[0];
        let reputation = i16::from_le_bytes([club[28], club[29]]);
        let local_market = match current_nation {
            None => primary_nation == country_id,
            Some(current) => {
                current == country_id
                    && (primary_nation == country_id || loyalty > 3 || ambition < 15)
            }
        };
        if local_market {
            let major_league_soccer = if &code == b"USA" && division >= 0 {
                self.source.seek(SeekFrom::Start(0))?;
                let index = Index::read(&mut self.source, self.length)?;
                let Some(competition) = indexed_interest_record::<107>(
                    &mut self.source,
                    &index,
                    "club_comp.dat",
                    division,
                )?
                else {
                    return Ok(None);
                };
                competition_record_name(&competition).eq_ignore_ascii_case(b"Major League Soccer")
            } else {
                false
            };
            wage = DomesticReferenceWage {
                code,
                market,
                reputation,
                club_type,
                age,
                current_reputation,
                primary_nation_matches: primary_nation == country_id,
                major_league_soccer,
                has_origin: origin.is_some(),
            }
            .adjust(wage);
        }
        if let Some(contract) = contract.filter(|contract| {
            origin.is_some_and(|club| club != destination) && contract.role >> 4 == 7
        }) {
            self.source.seek(SeekFrom::Start(contract.offset + 12))?;
            let mut salary = [0; 4];
            self.source.read_exact(&mut salary)?;
            wage = wage.min(i32::from_le_bytes(salary) as f32);
        }
        if origin.is_none() && current_reputation < 2_250 {
            wage = wage.min(cap as f32);
        }
        if origin.is_some()
            && ambition > 10
            && loyalty < 6
            && current_reputation > 6_750
            && roles.contains(&20)
            && age > 20
        {
            let factor = if roles[1] == 20 {
                if loyalty == 1 { 1.15 } else { 1.1 }
            } else if f64::from(wage) * 1.25 >= f64::from(cap) {
                1.0
            } else if roles[0] == 20 {
                if loyalty == 1 { 1.1 } else { 1.05 }
            } else if loyalty == 1 {
                1.2
            } else {
                1.15
            };
            wage = (f64::from(wage) * factor) as f32;
        }
        Ok(Some(minimum_reference_wage(
            wage, club_type, reputation, age,
        )))
    }

    fn saved_maximum_recruitment_wage(
        &mut self,
        player_id: i32,
        destination: i32,
        rules: InterestRules,
    ) -> Result<Option<i32>> {
        let player = self.player(player_id)?;
        let Some(club) = self.club(destination) else {
            return Ok(None);
        };
        if !u64::try_from(club.manager).is_ok_and(|id| self.human_staff_range.contains(&id)) {
            return Ok(None);
        }
        let Some(country) = self
            .countries
            .iter()
            .find(|country| country.id == club.nation)
        else {
            return Ok(None);
        };
        let code = country.code;
        let basque_market = matches!(&code, b"ESP" | b"ESC") && is_basque_wage_club(&club.name);
        let club_offset = club.offset;
        let manager = club.manager;
        let current_club = player.club_id;
        let preference_id = player.preference_id;
        let contract = player.contracts.primary;
        let rating = |offset| {
            i16::from_le_bytes([
                player.attributes.player[offset],
                player.attributes.player[offset + 1],
            ])
        };
        let wages = WageCapPlayer {
            age: player.birth[8] as i8,
            current_ability: player.abilities.ca,
            current_reputation: rating(2),
            world_reputation: rating(4),
            has_international_caps: player.international.caps > 0,
        };
        let Some(finance) = self.saved_interest_finances(destination)? else {
            return Ok(None);
        };
        let mut club = [0; 95];
        self.source.seek(SeekFrom::Start(club_offset + 100))?;
        self.source.read_exact(&mut club)?;
        let club_type = club[0];
        if club_type == 3 {
            return Ok(Some(0));
        }
        let mut current_wage = [0; 4];
        if let Some(contract) = contract {
            self.source.seek(SeekFrom::Start(contract.offset + 12))?;
            self.source.read_exact(&mut current_wage)?;
        }
        let current_wage = i32::from_le_bytes(current_wage);
        let chairman = i32_at(&club, 91);
        let chairman_effect = if chairman >= 0
            && i32::from(finance.reputation) < i32::from(wages.current_reputation) + 1_250
        {
            self.source.seek(SeekFrom::Start(0))?;
            let index = Index::read(&mut self.source, self.length)?;
            let Some(chairman_row) = indexed_interest_record::<STAFF_SIZE>(
                &mut self.source,
                &index,
                "staff.dat",
                chairman,
            )?
            else {
                return Ok(None);
            };
            let nonplayer_id = i32_at(&chairman_row, 105);
            if nonplayer_id < 0 {
                None
            } else {
                let Some(attributes) = indexed_interest_record::<68>(
                    &mut self.source,
                    &index,
                    "nonplayer.dat",
                    nonplayer_id,
                )?
                else {
                    return Ok(None);
                };
                let preferences = self.preferences.get(&preference_id);
                if preference_id >= 0 && preferences.is_none() {
                    return Ok(None);
                }
                let likes_destination_or_chairman = preferences.is_some_and(|entry| {
                    entry.lists[0].contains(&destination) || entry.lists[2].contains(&chairman)
                });
                let ambitious_manager = if (attributes[15] as i8) < 6 {
                    self.saved_wage_manager_support(&index, manager)?
                } else {
                    false
                };
                Some(WageChairman {
                    ambition: chairman_row[87] as i8,
                    business: attributes[15] as i8,
                    resources: attributes[32] as i8,
                    likes_destination_or_chairman,
                    ambitious_manager,
                    stock_market: club[30] != 0,
                })
            }
        } else {
            None
        };
        let wages_at_destination = (current_club == Some(destination)).then_some(current_wage);
        let market = if matches!(
            &code,
            b"ENG" | b"ING" | b"ITA" | b"GER" | b"ALE" | b"FRA" | b"ESP" | b"ESC"
        ) {
            let Some((queue, _)) = &self.release_queue else {
                return Ok(None);
            };
            let Some(scouted) = queue.scouted_club_reputation(&mut self.source, destination)?
            else {
                return Ok(None);
            };
            Some(WageMarket {
                wealth: wage_wealth_band(finance.balance, finance.reputation, false, rules),
                scouted,
                stock_market: club[30] != 0,
                increased_domestic_limits: matches!(
                    &code,
                    b"ENG" | b"ING" | b"ITA" | b"ESP" | b"ESC"
                ),
                basque_market,
            })
        } else {
            None
        };
        Ok(Some(wages.maximum_offer(
            finance,
            club_type,
            current_wage,
            wages_at_destination,
            chairman_effect,
            market,
        )))
    }

    fn saved_wage_manager_support(&mut self, index: &Index, manager: i32) -> Result<bool> {
        let Some(manager) =
            indexed_interest_record::<STAFF_SIZE>(&mut self.source, index, "staff.dat", manager)?
        else {
            return Ok(false);
        };
        if manager[87] <= 15 {
            return Ok(false);
        }
        let attributes = indexed_interest_record::<68>(
            &mut self.source,
            index,
            "nonplayer.dat",
            i32_at(&manager, 105),
        )?;
        Ok(attributes
            .is_some_and(|attributes| i16::from_le_bytes([attributes[10], attributes[11]]) > 7_250))
    }

    fn saved_normalized_reference_wage(
        &mut self,
        player_id: i32,
        destination_id: i32,
    ) -> Result<Option<f32>> {
        let player = self.player(player_id)?;
        let Some(destination) = self.club(destination_id) else {
            return Ok(None);
        };
        let Ok(original_staff_count) = i32::try_from(self.human_staff_range.start) else {
            return Ok(None);
        };
        if player.staff_id < 0 || player.staff_id >= original_staff_count || !player.editable {
            return Ok(None);
        }

        let Some(fifa_rules) = self.interest_fifa_rules else {
            return Ok(None);
        };
        let country = |id| self.countries.iter().find(|country| country.id == id);
        let Some(destination_country) = country(destination.nation) else {
            return Ok(None);
        };
        let native_country = country(player.nations[0]);
        let current_club = player.club_id.and_then(|id| self.club(id));
        let source_contract_club = player
            .contracts
            .primary
            .filter(|contract| contract.flags & 0x3f != 5)
            .and_then(|contract| self.club(contract.club));
        let source_country = source_contract_club.and_then(|club| country(club.nation));
        let different_region = native_country.is_some_and(|nation| {
            nation.interest_region != destination_country.interest_region
                && if source_contract_club.is_some() {
                    source_country.is_some_and(|source| {
                        source.interest_region != destination_country.interest_region
                    })
                } else {
                    true
                }
        });
        let major_country = matches!(
            &destination_country.code,
            b"ENG" | b"ING" | b"FRA" | b"GER" | b"ALE" | b"NED" | b"HOL" | b"ITA" | b"ESP" | b"ESC"
        );
        let higher_ceilings = matches!(
            &destination_country.code,
            b"ENG" | b"ING" | b"ITA" | b"ESP" | b"ESC"
        );
        let transfer_class = destination_country.interest_transfer_class;
        let moving_to_same_country = current_club
            .is_some_and(|club| club.id == destination.id || club.nation == destination_country.id);
        let boosted_league = fifa_rules && major_country;

        let [home, current, world] = [0, 2, 4].map(|offset| {
            i16::from_le_bytes(
                player.attributes.player[offset..offset + 2]
                    .try_into()
                    .unwrap(),
            )
        });
        let [
            goalkeeper,
            sweeper,
            defender,
            defensive_midfielder,
            midfielder,
            attacking_midfielder,
            attacker,
        ] = [6, 7, 8, 9, 10, 11, 12].map(|offset| player.attributes.player[offset] as i8);
        let inputs = ReferenceWagePlayer {
            staff_id: player.staff_id,
            age: player.birth[8] as i8,
            current_ability: player.abilities.ca,
            potential_ability: player.abilities.pa,
            home_reputation: home,
            current_reputation: current,
            world_reputation: world,
            goalkeeper,
            sweeper,
            defender,
            defensive_midfielder,
            midfielder,
            attacking_midfielder,
            attacker,
            ambition: player.attributes.staff[1] as i8,
            loyalty: player.attributes.staff[3] as i8,
        };
        let economic_band = source_country.map_or_else(
            || {
                if world > 4_250 {
                    1
                } else {
                    native_country.map_or(3, |nation| nation.interest_economic_band)
                }
            },
            |origin| origin.interest_economic_band,
        );
        let has_source_contract = source_contract_club.is_some();
        let offset = destination.offset;
        let mut club = [0; 131];
        self.source.seek(SeekFrom::Start(offset))?;
        self.source.read_exact(&mut club)?;
        let club_type = club[100];
        let reputation = i16::from_le_bytes(club[128..130].try_into().unwrap());
        let reputation_band = i32::from(reputation) / 500;
        let reputation_band = if club_type == 2 && has_source_contract {
            reputation_band.clamp(1, 4)
        } else {
            reputation_band + 1
        };
        let base = inputs.initial_wage(
            1,
            original_staff_count,
            ReferenceWageMarket {
                can_increase_for_a_move: !moving_to_same_country
                    || (reputation >= 5_750 && transfer_class >= 12),
                boosted_league,
                outside_region: different_region,
            },
        );
        Ok(Some(inputs.adjust_wage_for_destination(
            base,
            ReferenceWageDestination {
                reputation,
                reputation_band,
                economic_band,
                club_level: club[130],
                uses_higher_ceilings: higher_ceilings,
                boosted_league,
            },
        )))
    }
}

fn competition_record_name(row: &[u8; 107]) -> &[u8] {
    let name = &row[4..55];
    &name[..name
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name.len())]
}

struct MoveLanguage {
    fluency: u8,
    same_continent: bool,
    age: i8,
}

#[derive(Debug)]
struct OriginLanguageReputation {
    club: Option<i32>,
    reputation: i16,
}

struct MoveReputationComparison {
    destination: i16,
    origin: i16,
    player_reputations: [i16; 3],
    club_reputation: i16,
    ambition: i8,
    contract_flags: u32,
}

impl MoveReputationComparison {
    fn adjust(&self, tenure: TransferTenure) -> f64 {
        let gap = i32::from(self.destination) - i32::from(self.origin);
        let gap = f64::from(gap);
        let gap = if gap < 0.0 && gap > -5_000.0 && self.contract_flags & 0x10 != 0 {
            let drop = -gap;
            (drop * -0.0002) * drop
        } else if gap > 0.0 {
            let factor = if self.contract_flags & 1 != 0 {
                2.5
            } else {
                f64::from(self.ambition) * 0.087_719_298_245_614_03 + 0.75
            };
            gap * factor
        } else if tenure.score > 10.0 {
            gap * (1.1 - 0.01 * tenure.score).clamp(0.1, 1.0)
        } else {
            gap
        };
        let score = if gap > 0.0 && tenure.tenure_factor < 1.0 {
            let increase = (gap * 0.02).min(100.0);
            let factor = (increase + (100.0 - increase) * tenure.tenure_factor) * 0.01;
            tenure.score * factor
        } else {
            tenure.score
        };
        let odds = (gap * 0.000_161_290_322_580_645_16 + 1.0).max(0.001);
        let odds = if self.contract_flags & 0x100 != 0 {
            odds * 1.5
        } else {
            odds
        };
        let score = (odds * score) * odds;
        if self.contract_flags & 1 != 0 {
            score * odds
        } else {
            score
        }
    }

    fn player_factor(&self) -> f64 {
        let reputation = self
            .player_reputations
            .into_iter()
            .map(i32::from)
            .sum::<i32>()
            / 3;
        1.0 + 0.000125 * f64::from(i32::from(self.club_reputation) - reputation)
    }
}

fn adjust_economic_move(
    score: f64,
    origin: &DestinationReputation,
    destination: &DestinationReputation,
    same_club_continent: bool,
    leaves_europe: bool,
) -> f64 {
    if origin.economy == destination.economy {
        return if leaves_europe { score * 0.4 } else { score };
    }
    let from = f64::from(origin.economy) * f64::from(destination.division as i16);
    let to = f64::from(destination.economy) * f64::from((origin.division as i16).max(500));
    let ratio = (from / to).clamp(0.01, 10.0);
    let score = score * ratio;
    if !same_club_continent && ratio < 1.0 {
        score * 0.2
    } else {
        score
    }
}

fn read_club_staff_reputation(
    input: &mut (impl Read + Seek),
    index: &Index,
    club: i32,
) -> Result<Option<[i16; 3]>> {
    const WIDTH: u64 = 73;
    let (Ok(block), Ok(club)) = (index.block("man_conf.dat"), u64::try_from(club)) else {
        return Ok(None);
    };
    if block.size < 4 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset))?;
    let mut count = [0; 4];
    input.read_exact(&mut count)?;
    let count = u64::from(u32::from_le_bytes(count));
    if club >= count || count > (block.size - 4) / WIDTH {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + 4 + club * WIDTH + 6))?;
    let mut fields = [0; 6];
    input.read_exact(&mut fields)?;
    Ok(Some([0, 2, 4].map(|offset| {
        i16::from_le_bytes([fields[offset], fields[offset + 1]])
    })))
}

fn read_fallback_competition(
    input: &mut (impl Read + Seek),
    index: &Index,
    club_id: i32,
) -> Result<Option<i32>> {
    let (Ok(general), Ok(staff), Ok(clubs), Ok(club_id)) = (
        index.block("general.dat"),
        index.block("staff.dat"),
        index.block("club.dat"),
        u64::try_from(club_id),
    ) else {
        return Ok(None);
    };
    let staff_count = staff.size / STAFF_SIZE as u64;
    let club_count = clubs.size / super::CLUB_SIZE as u64;
    const LINKS_COUNT_OFFSET: u64 = 4_003;
    const FALLBACK_SIZE: u64 = 6;
    let end = staff_count
        .checked_mul(LINK_SIZE as u64)
        .and_then(|size| size.checked_add(LINKS_COUNT_OFFSET + 4))
        .and_then(|start| start.checked_add(club_count.checked_mul(FALLBACK_SIZE)?));
    let Some(end) = end.filter(|&end| end <= general.size) else {
        return Ok(None);
    };
    if club_id >= club_count {
        return Ok(None);
    }
    let mut field = [0; 4];
    input.seek(SeekFrom::Start(general.offset))?;
    input.read_exact(&mut field)?;
    if i32::from_le_bytes(field).unsigned_abs() < 0x3e022 {
        return Ok(Some(-1));
    }
    input.seek(SeekFrom::Start(general.offset + LINKS_COUNT_OFFSET))?;
    input.read_exact(&mut field)?;
    if u64::from(u32::from_le_bytes(field)) != staff_count {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(
        general.offset + end - (club_count - club_id) * FALLBACK_SIZE,
    ))?;
    input.read_exact(&mut field)?;
    Ok(Some(i32::from_le_bytes(field)))
}

impl MoveLanguage {
    fn adjust(&self, score: f64, destination_reputation: i16) -> f64 {
        if self.age < 18 && self.fluency < 5 && !self.same_continent {
            return 0.0;
        }
        score * self.factor(destination_reputation)
    }

    fn factor(&self, reputation: i16) -> f64 {
        let fluency = f64::from(self.fluency);
        let reputation = f64::from(reputation);
        let reputation_factor = (reputation * 0.000_066_666_666_666_666_67) * reputation;
        (fluency * 0.1).max(reputation_factor / (12_000.0 - 200.0 * fluency)) + 0.2
    }
}

fn destination_form_reputation(
    division_reputation: i16,
    competition: Option<(i16, bool)>,
    standings: Option<(u8, u8)>,
) -> i16 {
    let Some((reputation, special_competition)) = competition else {
        return (0.8 * f64::from(division_reputation)).min(7_000.0) as i16;
    };
    let base = if special_competition {
        15_000
    } else {
        reputation.wrapping_mul(600)
    };
    match standings {
        Some((0, rank @ 1..=16)) => {
            ((1.32 - 0.02 * f64::from(rank)) * f64::from(base)) as i32 as i16
        }
        _ => base,
    }
}

fn destination_manager_reputation(
    reputation_for_player: i16,
    club_staff_reputation: Option<[i16; 3]>,
) -> i16 {
    let Some([first, second, third]) = club_staff_reputation else {
        return reputation_for_player;
    };
    let staff = ((f64::from(second) + f64::from(third)) * 0.25 + f64::from(first) * 0.5) as i16;
    let manager = f64::from(reputation_for_player);
    let staff = f64::from(staff);
    let value = if staff < 5_000.0 {
        let divisor = 5.0 - staff * 0.0008;
        (manager / divisor).max(manager - 1_000.0 * divisor)
    } else {
        let multiplier = 0.5 + staff * 0.0001;
        (manager * multiplier).min(manager + multiplier * 1_000.0)
    };
    value as i32 as i16
}

fn weighted_club_reputation(
    club_reputation: i16,
    economy: i8,
    wealth_band: Option<i8>,
    observed_reputation: i16,
) -> i16 {
    let reputation = f64::from(club_reputation);
    let adjusted = match (economy, wealth_band) {
        (1, Some(1)) => (reputation * 1.25).max(reputation + 750.0) as i32 as i16,
        (1, Some(2)) => (reputation * 1.5).max(reputation + 1_500.0) as i32 as i16,
        _ => club_reputation,
    };
    let observed = observed_reputation.max(adjusted);
    (f64::from(adjusted) * 0.65 + f64::from(observed) * 0.35) as i32 as i16
}

struct DestinationWeights {
    form: f32,
    division: f32,
    city: f32,
}

impl DestinationWeights {
    fn for_search(ambition: i8, professionalism: i8, contract_flags: u32) -> Self {
        let ambition = f64::from(ambition);
        let mut weights = Self {
            form: (0.5 + ambition * 0.05) as f32,
            division: (0.8 + ambition * 0.02) as f32,
            city: (1.4 - ambition * 0.025 - f64::from(professionalism) * 0.025) as f32,
        };
        if contract_flags & 0x10 != 0 {
            weights.division = (f64::from(weights.division) * 1.5) as f32;
        }
        if contract_flags & 0x100 != 0 {
            weights.division = (f64::from(weights.division) * 1.5) as f32;
        }
        if contract_flags & 1 != 0 {
            weights.form = (f64::from(weights.form) * 1.5) as f32;
        }
        weights.form *= 1.1_f32;
        weights
    }

    fn combine(
        &self,
        form_reputation: i16,
        division_reputation: i16,
        city_reputation: i16,
        adjusted_club_reputation: i16,
        manager_reputation: i16,
    ) -> i16 {
        let [form, division, city] = [self.form, self.division, self.city].map(f64::from);
        let denominator = (form + division + city + 2.0) as f32;
        let denominator = if denominator <= 0.0 { 0.5 } else { denominator };
        let numerator = form * f64::from(form_reputation)
            + division * f64::from(division_reputation)
            + city * f64::from(city_reputation)
            + f64::from(adjusted_club_reputation)
            + f64::from(manager_reputation);
        (numerator / f64::from(denominator)) as i32 as i16
    }
}

fn scale_language_reputation(
    weighted_reputation: i16,
    club_type: u8,
    has_move_flag: bool,
    capped_international: bool,
) -> i16 {
    expand_move_reputation(adjust_move_reputation_for_club_type(
        weighted_reputation,
        club_type,
        has_move_flag,
        capped_international,
    ))
}

fn adjust_move_reputation_for_club_type(
    weighted_reputation: i16,
    club_type: u8,
    has_move_flag: bool,
    capped_international: bool,
) -> i16 {
    let mut reputation = i32::from(weighted_reputation);
    let reduce = |value: i32| (value / 2).min(value - 2_000);
    if club_type != 1 {
        if !has_move_flag || capped_international {
            reputation = reduce(reputation);
        }
        if club_type == 3 {
            reputation = reduce(reputation);
        }
    }
    reputation as i16
}

fn expand_move_reputation(reputation: i16) -> i16 {
    let converted = (1.5 * f64::from(reputation) - 5_000.0) as i32 as i16;
    converted.wrapping_add(5_000)
}

fn indexed_interest_record<const SIZE: usize>(
    source: &mut (impl Read + Seek),
    index: &Index,
    name: &str,
    id: i32,
) -> Result<Option<[u8; SIZE]>> {
    let (Ok(id), Ok(block)) = (u64::try_from(id), index.block(name)) else {
        return Ok(None);
    };
    if !block.size.is_multiple_of(SIZE as u64) || id >= block.size / SIZE as u64 {
        return Ok(None);
    }
    source.seek(SeekFrom::Start(block.offset + id * SIZE as u64))?;
    let mut row = [0; SIZE];
    source.read_exact(&mut row)?;
    Ok((i64::from(i32_at(&row, 0)) == id as i64).then_some(row))
}

#[derive(Debug, PartialEq, Eq)]
struct DestinationReputation {
    city: i32,
    division: i32,
    economy: i32,
}

impl DestinationReputation {
    fn new(
        club: i16,
        attendance: i32,
        city_rating: Option<i8>,
        division: Option<i16>,
        economic_band: i8,
    ) -> Self {
        let club = i32::from(club);
        let city_baseline = (f64::from(club) * 0.285_714_285_714_285_7) as i32;
        let city = match city_rating {
            None => city_baseline,
            Some(0) => club / 2,
            Some(rating) => city_baseline.max(i32::from(rating) * club / 15),
        };
        let division = division.map_or(club, |reputation| {
            let league = i32::from(reputation) * 500;
            if club >= 7_500 && attendance > 35_000 {
                league.max(club)
            } else {
                league.max(club / 2 + league / 2)
            }
        });
        let economy = match economic_band {
            1..=3 => i32::from(economic_band).pow(2),
            _ => 9,
        };
        Self {
            city,
            division,
            economy,
        }
    }
}

impl OpeningInputs {
    fn can_evaluate(self, rules: InterestRules) -> bool {
        within_search_reputation(self.player_world_reputation, self.destination_reputation)
            && self.has_player_nation
            && self.has_destination_nation
            && !self.has_future_transfer
            && (!matches!(rules, InterestRules::Restructures2627) || self.loan_contract_index < 0)
            && self.general_flags & 0x30 == 0
    }
}

#[derive(Clone, Copy)]
struct InterestNation {
    id: i32,
    code: [u8; 3],
}

fn counts_as_foreign(
    destination: InterestNation,
    nationalities: [Option<InterestNation>; 2],
    groups_enabled: bool,
    is_eu_or_primary_swiss: bool,
    contract_start: Option<Date>,
) -> bool {
    if nationalities
        .iter()
        .flatten()
        .any(|nation| nation.id == destination.id)
    {
        return false;
    }
    if !groups_enabled {
        return true;
    }

    const BRITAIN_AND_IRELAND: [[u8; 3]; 7] = [
        *b"ENG", *b"ING", *b"IRL", *b"NIR", *b"SCO", *b"ESC", *b"WAL",
    ];
    let primary = nationalities[0].map(|nation| nation.code);
    match &destination.code {
        code if BRITAIN_AND_IRELAND.contains(code) => !nationalities
            .iter()
            .flatten()
            .any(|nation| BRITAIN_AND_IRELAND.contains(&nation.code)),
        b"AUS" | b"NZL" => !matches!(primary.as_ref(), Some(b"AUS" | b"NZL")),
        b"ITA" => primary != Some(*b"UKR"),
        b"POR" => is_eu_or_primary_swiss || !contract_start.is_some_and(|date| date.year() < 2002),
        _ => true,
    }
}

enum InitialStatus {
    Contracted,
    ScheduledContract { end: Date },
    WithoutContractClub { last_joined: Date },
}

fn starting_score(today: Date, status: InitialStatus) -> f64 {
    match status {
        InitialStatus::Contracted => 2.75,
        InitialStatus::ScheduledContract { end } => {
            (1.1 - f64::from(interest_game_day(end) - interest_game_day(today)) * 0.002) * 2.75
        }
        InitialStatus::WithoutContractClub { last_joined } => {
            let days = interest_game_day(today) - interest_game_day(last_joined);
            2.75 + (f64::from(days.wrapping_mul(days)) * 0.001_111_111_111_111_111_1).min(12.0)
        }
    }
}

fn interest_game_day(date: Date) -> i32 {
    let raw = date.encode();
    365 * i32::from(date.year()) + i32::from(i16::from_le_bytes([raw[0], raw[1]]))
}

#[derive(Debug, PartialEq)]
struct TransferTenure {
    score: f64,
    tenure_factor: f64,
}

impl TransferTenure {
    fn for_free_agent(score: f64) -> Self {
        Self {
            score: score * 1.75,
            tenure_factor: 1.0,
        }
    }

    fn for_listed_player(score: f64, sale_bonus: Option<bool>) -> Self {
        let score = match sale_bonus {
            Some(stronger_destination) => {
                let score = score * 2.5;
                if score < 2.0 && stronger_destination {
                    (score + 1.0).min(2.0)
                } else {
                    score
                }
            }
            None => score,
        };
        Self {
            score,
            tenure_factor: 1.0,
        }
    }

    fn for_contracted_player(
        score: f64,
        sale_bonus: Option<bool>,
        days: i32,
        loyalty: i8,
        flags: u32,
    ) -> Self {
        let score = Self::for_listed_player(score, sale_bonus).score;
        let loyalty = i32::from(loyalty);
        if flags == 0 && days < (loyalty + 8) * 15 {
            return Self {
                score: 0.0,
                tenure_factor: 1.0,
            };
        }
        let days = days * 20 / (loyalty + 10).max(1);
        if days <= 0 {
            return Self {
                score: 0.0,
                tenure_factor: 1.0,
            };
        }
        Self {
            score,
            tenure_factor: f64::from(days.min(400)) * 0.0025,
        }
    }
}

fn apply_club_preferences(
    mut score: f64,
    dislikes_destination: bool,
    dislikes_source: Option<i8>,
    favours_source_and_wants_to_stay: bool,
    favours_destination: bool,
) -> f64 {
    if dislikes_destination {
        score *= 0.33;
    }
    if let Some(personality_sum) = dislikes_source {
        score *= match personality_sum {
            46.. => 1.25,
            26..=45 => 1.5,
            _ => 2.0,
        };
    }
    if favours_source_and_wants_to_stay {
        score *= 0.5;
    }
    if favours_destination {
        score *= 3.0;
    }
    score
}

fn in_glasgow_pair(name: &str) -> bool {
    name.eq_ignore_ascii_case("Glasgow Celtic") || name.eq_ignore_ascii_case("Glasgow Rangers")
}

struct ClubRelationship {
    paired_glasgow_clubs: bool,
    balkans_multiplier: f64,
    derby: bool,
    same_league_clash: bool,
    destination_is_italian: bool,
}

impl ClubRelationship {
    fn adjust(self, mut score: f64, loyalty: i8) -> f64 {
        let divisor = f64::from(loyalty.max(1));
        if self.paired_glasgow_clubs {
            return score * (0.025 / divisor);
        }
        if self.balkans_multiplier != 1.0 {
            return score * self.balkans_multiplier;
        }
        let italian_rivalry_factor = 1.0 - 0.02 * f64::from(loyalty);
        if self.derby {
            score *= if self.destination_is_italian {
                italian_rivalry_factor
            } else {
                0.2 / divisor
            };
        }
        if self.same_league_clash {
            score *= if self.destination_is_italian {
                italian_rivalry_factor
            } else {
                0.75 / divisor
            };
        }
        score
    }
}

struct ManagerPreferences {
    likes_destination: bool,
    dislikes_destination: bool,
    likes_source: bool,
    dislikes_source: bool,
}

impl ManagerPreferences {
    fn adjust(self, mut score: f64) -> f64 {
        if self.likes_destination {
            score *= 2.0;
        }
        if self.dislikes_destination {
            score *= 0.33;
        }
        if self.dislikes_source {
            score *= 2.0;
        }
        if self.likes_source {
            score *= 0.5;
        }
        score
    }
}

struct MovingContractFactors {
    contract_sentiment: Option<i8>,
    destination_manager_loyalty: Option<i8>,
    current_role: u8,
    contract_move_flag: bool,
    player_age: i8,
    capped_international: bool,
}

impl MovingContractFactors {
    fn adjust(self, mut score: f64) -> f64 {
        if let Some(sentiment) = self.contract_sentiment {
            let factor = 1.0 - 0.0025 * f64::from(sentiment);
            score *= factor;
            if factor > 1.01 {
                score *= factor;
            }
        }
        if let Some(loyalty) = self.destination_manager_loyalty {
            score *= 0.5 + f64::from(loyalty) * 0.025;
        }
        let younger_international = self.player_age < 32 && self.capped_international;
        score *= match self.current_role {
            1 => 0.65,
            2 | 5 => 0.75,
            3 => 0.9,
            4 => 1.8,
            6 => 1.1,
            7 => 7.0,
            _ => 1.0,
        };
        if self.current_role == 4 && (24..32).contains(&self.player_age) {
            score *= 2.0;
        }
        if younger_international {
            match self.current_role {
                4 | 5 => score *= 2.0,
                6 => score *= 4.0,
                _ => {}
            }
        }
        // The player search requests role 1 even when the player's current role is different.
        score
            * if self.contract_move_flag {
                2.0
            } else {
                1.538_461_538_461_538_3
            }
    }
}

struct CurrentWage {
    weekly: i32,
    source_is_destination: bool,
    contract_flags: u32,
    transfer_listed_or_requested: bool,
    morale: i8,
    contract_sentiment: i8,
}

impl CurrentWage {
    fn willingness_to_take_less(&self) -> f64 {
        let mut willingness = 0.0;
        if self.contract_flags & 0x100 != 0 {
            willingness += 10.0;
        }
        if self.transfer_listed_or_requested {
            willingness += 10.0;
        }
        if self.morale < 0 {
            willingness -= f64::from(self.morale) * 0.2;
        }
        if self.contract_flags != 0 {
            willingness -= f64::from(self.contract_sentiment) * 0.2;
        }
        willingness.clamp(0.0, 20.0)
    }
}

struct WageOffer {
    default_wage: f64,
    maximum_wage: i32,
    current: Option<CurrentWage>,
}

struct ReferenceWagePlayer {
    staff_id: i32,
    age: i8,
    current_ability: i16,
    potential_ability: i16,
    home_reputation: i16,
    current_reputation: i16,
    world_reputation: i16,
    goalkeeper: i8,
    sweeper: i8,
    defender: i8,
    defensive_midfielder: i8,
    midfielder: i8,
    attacking_midfielder: i8,
    attacker: i8,
    ambition: i8,
    loyalty: i8,
}

struct ReferenceWageMarket {
    can_increase_for_a_move: bool,
    boosted_league: bool,
    outside_region: bool,
}

impl ReferenceWagePlayer {
    fn positional_coefficient(&self, offered_role: u8) -> f64 {
        if matches!(offered_role, 5 | 6) {
            if self.current_reputation < 2_500 {
                return 9_350.0;
            }
            if self.current_reputation < 6_250 {
                return 11_000.0;
            }
        }
        if self.attacker >= 15 {
            if self.current_reputation > 6_750 && self.age < 31 {
                return if self.loyalty < 15 {
                    82_500.0
                } else {
                    70_000.0
                };
            }
            return 55_000.0;
        }
        if [
            self.defensive_midfielder,
            self.midfielder,
            self.attacking_midfielder,
        ]
        .into_iter()
        .any(|rating| rating >= 15)
        {
            if self.current_reputation > 7_250 && self.age < 31 {
                return if self.loyalty < 14 {
                    67_750.0
                } else {
                    60_000.0
                };
            }
            return 44_000.0;
        }
        if self.goalkeeper == 20 {
            if self.world_reputation > 7_250 && self.loyalty < 3 && self.age < 34 {
                return 37_500.0;
            }
            return 22_000.0;
        }
        if (self.sweeper >= 15 || self.defender >= 15)
            && self.current_reputation > 7_500
            && self.loyalty < 6
            && self.age < 33
        {
            return 50_000.0;
        }
        27_500.0
    }

    fn initial_wage(
        &self,
        offered_role: u8,
        original_staff_count: i32,
        market: ReferenceWageMarket,
    ) -> f32 {
        let mut coefficient = self.positional_coefficient(offered_role);
        let world = i32::from(self.world_reputation);
        let loyalty = i32::from(self.loyalty);
        let move_threshold = 25 * (loyalty + 230) - 10 * i32::from(self.ambition);
        if market.can_increase_for_a_move && (19..32).contains(&self.age) && world > move_threshold
        {
            coefficient = if self.goalkeeper == 20 {
                coefficient.max(75_000.0)
            } else if coefficient == 92_500.0 || (coefficient == 75_000.0 && world > 7_250) {
                105_000.0
            } else if world > 7_250 || coefficient == 75_000.0 {
                coefficient.max(92_500.0)
            } else {
                coefficient.max(75_000.0)
            };
        }
        if market.boosted_league && coefficient > 11_000.0 {
            coefficient *= match self.current_reputation {
                6_751.. if loyalty == 1 => 1.15,
                6_751.. if loyalty < 6 => 1.125,
                6_751.. => 1.1,
                4_251..=6_750 => 1.025,
                _ => 1.0,
            };
        }

        let home = i32::from(self.home_reputation);
        let current = i32::from(self.current_reputation);
        let mut reputation = home.max(current).max(world);
        if world < 1_750 && reputation > 3_250 {
            reputation = 3_250 - ((f64::from(reputation) - 3_250.0) * -0.2) as i32;
        }
        if [75_000.0, 92_500.0, 105_000.0].contains(&coefficient) {
            reputation = reputation.max(7_250);
        }
        let ability = i32::from(self.current_ability) + i32::from(self.potential_ability);
        let fraction = (f64::from(self.staff_id) / f64::from(original_staff_count)) as f32;
        let staff_offset = (f64::from(fraction) * 8.0 - 4.0) as i32;
        let mut wage_factor =
            (50 * ability + home + current + world + 4 * reputation) / 9 + staff_offset;
        if market.outside_region {
            if (wage_factor as u32) < 1_500 {
                wage_factor = 1_500;
            } else {
                wage_factor = (f64::from(wage_factor as u32) * 1.05) as i64 as i32;
            }
        } else if (wage_factor as u32) <= 1 {
            wage_factor = 1;
        }
        let squared = (wage_factor as u32).wrapping_mul(wage_factor as u32);
        (f64::from(squared) * coefficient * 1e-8).max(175.0) as f32
    }

    fn adjust_wage_for_destination(&self, wage: f32, destination: ReferenceWageDestination) -> f32 {
        let mut wage = (f64::from(wage)
            * match destination.economic_band {
                1 => 1.0,
                2 => 0.75,
                _ => 0.5,
            }) as f32;
        let reputation = i32::from(destination.reputation);
        let band = destination.reputation_band;
        if reputation != 0 {
            let ratio = if reputation < 2_500 {
                f64::from(self.world_reputation) * f64::from(0.0004_f32)
            } else {
                f64::from(self.world_reputation) / f64::from(500 * band)
            };
            let ratio = if ratio < 0.85 {
                f64::from(0.85_f32)
            } else if ratio > 1.15 {
                f64::from(1.15_f32)
            } else {
                ratio
            };
            wage = (f64::from(wage) * ratio) as f32;
        }
        let ceiling = |amount| (band * amount) as f32;
        wage = match band {
            ..10 => wage.min(ceiling(2_500)),
            10..=14 => wage.min(ceiling(2_750)),
            _ if destination.uses_higher_ceilings && destination.club_level != 0 => {
                soften_ceiling(wage, ceiling(5_250), 0.1)
            }
            _ if destination.uses_higher_ceilings => soften_ceiling(wage, ceiling(7_500), 0.1),
            _ => soften_ceiling(wage, ceiling(3_250), 0.1),
        };
        let mut position_ceiling = if self.attacker == 20 {
            150_000.0_f32
        } else if [
            self.defensive_midfielder,
            self.midfielder,
            self.attacking_midfielder,
        ]
        .contains(&20)
        {
            125_000.0
        } else if self.defender == 20 {
            100_000.0
        } else {
            80_000.0
        };
        if destination.boosted_league && self.current_reputation > 7_250 {
            position_ceiling = (f64::from(position_ceiling) * 1.1) as f32;
        }
        soften_ceiling(wage, position_ceiling, 0.2)
    }
}

struct ReferenceWageDestination {
    reputation: i16,
    reputation_band: i32,
    economic_band: i8,
    club_level: u8,
    uses_higher_ceilings: bool,
    boosted_league: bool,
}

fn soften_ceiling(wage: f32, ceiling: f32, excess_multiplier: f64) -> f32 {
    if wage > ceiling {
        (f64::from(ceiling) + (f64::from(wage) - f64::from(ceiling)) * excess_multiplier) as f32
    } else {
        wage
    }
}

struct DomesticReferenceWage {
    code: [u8; 3],
    market: i8,
    reputation: i16,
    club_type: u8,
    age: i8,
    current_reputation: i16,
    primary_nation_matches: bool,
    major_league_soccer: bool,
    has_origin: bool,
}

impl DomesticReferenceWage {
    fn adjust(&self, wage: f32) -> f32 {
        let professional = self.club_type == 1;
        let rank = self.reputation / 50;
        let market = i16::from(self.market);
        let scaled = |base: f64| {
            let multiplier = if rank > market * 10 {
                ((f64::from(rank) / f64::from(market.max(1))) * 0.1 * base).min(1.0)
            } else {
                base
            };
            (f64::from(wage) * multiplier) as f32
        };
        let combined = |base, ceiling, excess| soften_ceiling(scaled(base), ceiling, excess);
        match &self.code {
            b"ENG" | b"ING" | b"ITA" | b"ESP" | b"ESC" => wage,
            b"JPN" => {
                let band = i32::from(self.reputation / 500) + 1;
                let band = if self.club_type == 2 && self.has_origin {
                    (band - 1).clamp(1, 4)
                } else {
                    band
                };
                soften_ceiling(wage.max((10 * band * band) as f32), 7_500.0, 0.25)
            }
            b"USA" => {
                let adjusted = (f64::from(wage) * 0.75) as f32;
                if self.major_league_soccer {
                    soften_ceiling(adjusted, 250.0, 0.15)
                } else if !self.primary_nation_matches {
                    soften_ceiling(adjusted, 3_250.0, 0.25)
                } else if self.age > 31 || (self.age < 24 && self.current_reputation < 3_750) {
                    soften_ceiling(adjusted, 1_250.0, 0.2)
                } else {
                    soften_ceiling(adjusted, 2_750.0, 0.2)
                }
            }
            b"KOR" => soften_ceiling(combined(0.25, 500.0, 0.5), 1_500.0, 0.5),
            b"SCO" => {
                let ceiling = if rank > market * 10 {
                    10_000.0
                } else if !self.has_origin {
                    7_250.0
                } else if self.current_reputation < 1_250 {
                    1_250.0
                } else if !(20..=32).contains(&self.age) && self.current_reputation < 2_750 {
                    3_250.0
                } else {
                    7_250.0
                };
                combined(0.25, ceiling, 0.25)
            }
            b"GER" | b"ALE" | b"FRA" | b"NED" | b"HOL" => combined(0.75, 20_000.0, 0.25),
            b"SWE" => combined(0.25, if professional { 500.0 } else { 150.0 }, 0.2),
            b"WAL" | b"FIN" | b"IRL" | b"NIR" | b"AUS" => {
                soften_ceiling(wage, if professional { 200.0 } else { 100.0 }, 0.15)
            }
            b"DEN" | b"NOR" => combined(0.5, if professional { 350.0 } else { 250.0 }, 0.1),
            b"BEL" => combined(0.45, if professional { 500.0 } else { 250.0 }, 0.2),
            b"POR" | b"CRO" | b"POL" => {
                combined(0.5, if professional { 500.0 } else { 250.0 }, 0.2)
            }
            b"BRA" | b"ARG" => combined(0.45, 25_000.0, 0.25),
            _ => soften_ceiling((f64::from(wage) * 0.3) as f32, 15_000.0, 0.25),
        }
    }
}

fn adjust_unattached_wage(wage: f32, days_since_joined: i32, destination_in_season: bool) -> f32 {
    let mut days = f64::from(days_since_joined.min(250));
    if destination_in_season {
        days += 60.0;
    }
    if days > 30.0 {
        days = (days - 30.0) * 0.2 + 30.0;
    }
    let multiplier = (1.375 - days * f64::from(0.0125_f32)).max(f64::from(0.2_f32));
    (f64::from(wage) * multiplier) as f32
}

fn minimum_reference_wage(wage: f32, club_type: u8, club_reputation: i16, age: i8) -> f32 {
    if club_type == 1 {
        if age < 20 && wage < 75.0 {
            return 75.0;
        }
        wage.max(100.0)
    } else if club_reputation > 2_250 {
        wage.max(75.0)
    } else {
        wage.max(50.0)
    }
}

fn adjust_key_player_wage(
    wage: f32,
    age: i8,
    club_type: u8,
    club_reputation: i16,
    destination_in_major_country: bool,
    current_contract_flags: u32,
) -> f32 {
    let multiplier = if club_type == 1 {
        0.00017
    } else if club_reputation > 2_250 {
        0.00012
    } else {
        0.0001
    };
    let reputation = f64::from(club_reputation);
    let scale = (reputation * multiplier).powi(6).min(1.0);
    let role_multiplier = if age < 20 {
        0.6
    } else if age >= 24 && destination_in_major_country {
        1.5
    } else {
        1.25
    };
    let floor = reputation * 3.0 * scale * role_multiplier;
    let wage = if f64::from(wage) < floor {
        ((f64::from(wage) + floor) * 0.5) as f32
    } else {
        wage
    };
    if current_contract_flags & 0x10 != 0 {
        (f64::from(wage) * 0.67) as f32
    } else {
        wage
    }
}

fn wage_wealth_band(
    balance: i64,
    reputation: i16,
    national_team: bool,
    rules: InterestRules,
) -> i8 {
    if national_team {
        return 0;
    }
    // In this patch the lookup adjusts the low word of the bank balance
    // before comparing it. Keep the correction local to the calculation.
    let balance =
        if matches!(rules, InterestRules::Restructures2627) && balance as i32 <= -1_500_000_000 {
            (balance & !i64::from(u32::MAX)) | 2_000_000_000_i64
        } else {
            balance
        };
    crate::session::financial_wealth_band(balance, i64::from(reputation))
}

fn finish_maximum_wage(
    calculated: i32,
    lower_bound: i32,
    upper_bound: i32,
    club_type: u8,
    club_reputation: i16,
) -> i32 {
    let adjusted = match club_type {
        1 if club_reputation < 2_250 && calculated > 2_100 => {
            2_100 + (f64::from(calculated - 2_100) * 0.2) as i32
        }
        1 => calculated.max(250),
        2 => {
            let wage = (f64::from(calculated) * 0.75) as i32;
            if club_reputation < 2_750 && wage > 1_200 {
                1_200 + (f64::from(wage - 1_200) * 0.2) as i32
            } else {
                wage.max(150)
            }
        }
        3 => return 0,
        _ => calculated,
    };
    adjusted
        .max(lower_bound + 100)
        .min(upper_bound)
        .max(lower_bound)
}

struct WageCapPlayer {
    age: i8,
    current_ability: i16,
    current_reputation: i16,
    world_reputation: i16,
    has_international_caps: bool,
}

struct WageChairman {
    ambition: i8,
    business: i8,
    resources: i8,
    likes_destination_or_chairman: bool,
    ambitious_manager: bool,
    stock_market: bool,
}

struct WageMarket {
    wealth: i8,
    scouted: i16,
    stock_market: bool,
    increased_domestic_limits: bool,
    basque_market: bool,
}

fn is_basque_wage_club(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "athletic club de bilbao"
            | "athletic club de bilbao b"
            | "s.d. éibar"
            | "amurrio c.f."
            | "c.d. aurrerá vitoria"
            | "barakaldo c.f."
            | "s.d. beasaín"
            | "bermeo club"
            | "gernika club"
            | "s.d. lemona"
            | "elgoibar c.d."
            | "hernani c.d."
            | "c.d. hernani"
            | "zalla u.c."
            | "cultural durango"
            | "s.d. amorebieta"
            | "arenas getxo bilbao"
            | "aurrerá ondarroa c.d."
            | "baskonia c.d."
            | "s.d. éibar b"
            | "u.d. san pedro"
            | "san pedro u.d."
            | "santurtzi c.d."
            | "sestao river club"
            | "tolosa c.f."
    )
}

impl WageMarket {
    fn role_limit(&self, reputation: i16) -> i32 {
        if !self.increased_domestic_limits || reputation <= 4_750 || !(0..=2).contains(&self.wealth)
        {
            return 0;
        }
        let reputation = i32::from(reputation);
        let wealth = self.wealth;
        let unrestricted = !self.stock_market || matches!(wealth, 1 | 2);
        let adjusted = match (wealth, reputation) {
            (2, 4_751..) if unrestricted => (reputation - 4_750) / 25 + 95,
            (2, 4_751..) => reputation / 50 + 15,
            (1, 5_251..) if unrestricted => (reputation - 5_250) / 25 + 105,
            (1, 5_251..) => reputation / 50 + 10,
            (0, 5_751..) if unrestricted => (reputation - 6_250) / 25 + 115,
            (0, 5_751..) => reputation / 50 + 5,
            _ => reputation / 50,
        };
        let adjusted = ((f64::from(adjusted) * 47.6) as i32).min(10_000);
        let offset = if self.stock_market { 1_250 } else { 750 };
        let multiplier = if adjusted < 5_750 || wealth == 0 {
            6
        } else if wealth == 1 {
            8
        } else {
            10
        };
        (adjusted - offset) * multiplier
    }
}

impl WageCapPlayer {
    fn maximum_offer(
        &self,
        finance: super::club_profile::InterestFinances,
        club_type: u8,
        current_wage: i32,
        wages_at_destination: Option<i32>,
        chairman: Option<WageChairman>,
        market: Option<WageMarket>,
    ) -> i32 {
        let reputation = f64::from(finance.reputation);
        let wage_reference =
            ((reputation * reputation) * 0.25) * 0.0001 + f64::from(finance.wage_reference);
        let initial = (wage_reference as i32).max(current_wage);
        let upper = wages_at_destination
            .map_or(0, |wage| wage.min(finance.wage_limit.saturating_mul(2)))
            .max(finance.wage_limit);
        let mut offer = initial;
        let upper = if self.current_reputation > 5_250 && self.age < 32 {
            upper.max(
                market
                    .as_ref()
                    .map_or(0, |market| market.role_limit(finance.reputation)),
            )
        } else {
            upper
        };
        let upper = self.soften_existing_limit(upper, 1);
        if let Some(market) = market {
            if market.basque_market {
                offer = (f64::from(offer) * 1.05) as i32;
            }
            let factor = (f64::from(market.scouted) / reputation.max(1_000.0)).clamp(1.0, 1.2);
            offer = (f64::from(offer) * factor) as i32;
            let bonus = if finance.reputation > 6_250 {
                if self.world_reputation > 5_250 {
                    1.1
                } else if self.current_reputation > 6_750 {
                    1.05
                } else {
                    1.0
                }
            } else if finance.reputation > 4_250 && self.current_reputation > 7_750 {
                1.02
            } else {
                1.0
            };
            offer = (f64::from(offer) * bonus) as i32;
        }
        if let Some(chairman) = chairman {
            let ambition = f64::from(chairman.ambition) * 0.01;
            offer = (f64::from(offer) * (0.9 + ambition)) as i32;
            if chairman.likes_destination_or_chairman {
                offer = (f64::from(offer) * (1.0 + ambition)) as i32;
            }
            let business = match chairman.business {
                ..6 if chairman.ambitious_manager => 1.1,
                ..6 => 1.05,
                16.. => 0.95,
                _ => 1.0,
            };
            offer = (f64::from(offer) * business) as i32;
            if !chairman.stock_market && chairman.resources > 15 && chairman.ambition > 15 {
                let multiplier = if finance.reputation < 2_750 || self.current_reputation < 7_250 {
                    1.05
                } else if finance.reputation < 5_750 {
                    1.1
                } else {
                    1.125
                };
                offer = (f64::from(offer) * multiplier) as i32;
            }
        }
        let offer = (f64::from(offer) * 1.25) as i32;
        finish_maximum_wage(offer, 100, upper, club_type, finance.reputation)
    }

    fn human_club_limit(&self, role: u8) -> i32 {
        let established_role = matches!(role, 1..=3);
        let ability = self.current_ability;
        match self.current_reputation {
            ..3750 => match ability {
                ..60 => {
                    if self.age <= 23 {
                        5_000
                    } else {
                        7_500
                    }
                }
                60..=99 => {
                    if !established_role && self.age < 24 {
                        10_000
                    } else {
                        15_000
                    }
                }
                _ => 25_000,
            },
            3750..=5249 => {
                if ability < 100 {
                    25_000
                } else {
                    30_000
                }
            }
            5250..=7249 => {
                if self.age > 34 && ability < 120 {
                    if established_role { 37_500 } else { 32_500 }
                } else if ability < 140 && self.world_reputation < 3_750 {
                    if self.has_international_caps {
                        45_000
                    } else {
                        40_000
                    }
                } else if !established_role {
                    45_000
                } else if self.has_international_caps {
                    57_500
                } else if ability < 140 {
                    65_000
                } else {
                    80_000
                }
            }
            _ if self.world_reputation >= 6_750 => 175_000,
            _ if self.has_international_caps => 125_000,
            _ => 100_000,
        }
    }

    fn soften_existing_limit(&self, limit: i32, role: u8) -> i32 {
        let cap = self.human_club_limit(role);
        if limit <= cap {
            return limit;
        }
        cap - ((f64::from(limit) - f64::from(cap)) * -0.1) as i32
    }
}

fn apply_wage_check(mut score: f64, offer: Option<WageOffer>) -> f64 {
    if score < 1.75 {
        return score;
    }
    let Some(offer) = offer else {
        return 0.0;
    };
    let scale = (3.5 / score.max(0.1)).max(0.9);
    let mut demand = offer.default_wage * scale;
    let maximum = f64::from(offer.maximum_wage);
    if demand * 0.65 > maximum {
        return 0.0;
    }

    let willingness = offer
        .current
        .as_ref()
        .map_or(0.0, CurrentWage::willingness_to_take_less);
    if demand > maximum {
        demand = ((20.0 - willingness) * demand + willingness * maximum.max(0.5 * demand)) * 0.05;
    }
    if demand > maximum && demand > 0.0 {
        let affordability = maximum / demand;
        if affordability < 0.7 {
            return 0.1;
        }
        score *= affordability;
        demand = maximum;
    }

    let Some(current) = offer.current else {
        return score;
    };
    let current_wage = f64::from(current.weekly).max(10.0);
    let ratio = if current.source_is_destination {
        current_wage / demand
    } else {
        demand / current_wage
    };
    let ratio = ratio.clamp(0.1, 10.0);
    if ratio >= 1.0 {
        score * ratio
    } else {
        score * (((20.0 - willingness) * ratio + willingness) * 0.05 / scale)
    }
}

struct SquadStatusPlayer {
    age: i8,
    ambition: i8,
    loyalty: i8,
    world_reputation: i16,
    current_reputation: i16,
}

struct SquadStatusContract {
    kind: u8,
    role_and_language: u8,
    morale: i8,
}

fn deserved_squad_status(player: SquadStatusPlayer, contract: Option<SquadStatusContract>) -> u8 {
    let Some(contract) = contract else {
        return 4;
    };
    if contract.kind & 0x3f == 5 {
        return 8;
    }
    let m = contract.morale;
    let prime_age = (24..34).contains(&player.age);
    let regular_status = || if m > 0 { 3 } else { 4 };
    let status_at_low_morale = |limit| if m <= limit { 7 } else { 4 };
    match contract.role_and_language >> 4 {
        0 if player.age > 21 => match m {
            76.. => 1,
            40..=75 => 2,
            10..=39 => 3,
            _ => status_at_low_morale(-30),
        },
        0 if m > 0 => 5,
        0 if m > -30 || player.ambition > 5 => 6,
        1 => match m {
            46.. => 1,
            26..=45 => 2,
            _ => 3,
        },
        2 => {
            let reputation = i32::from(player.world_reputation) + 25 * i32::from(player.ambition)
                - 10 * i32::from(player.loyalty);
            if m > 75 && reputation > 6_250 && prime_age {
                1
            } else if m > 25 {
                2
            } else {
                regular_status()
            }
        }
        3 if m > 55 && prime_age => 2,
        3 => regular_status(),
        4 if m > 65 && player.age > 23 => {
            if player.age < 34 {
                3
            } else {
                2
            }
        }
        4 if m > -30 => 4,
        4 if player.age >= 24 => 7,
        4 => 5,
        5 if player.age <= 24 => {
            if player.ambition > 5 && player.current_reputation > 1_250 {
                5
            } else {
                6
            }
        }
        5 if player.age > 34 => 4,
        5 if m > 75 => 2,
        5 if m > 0 => 3,
        5 => status_at_low_morale(-30),
        6 if player.age > 23 => match m {
            76.. => 1,
            31..=75 => 2,
            1..=30 => 3,
            _ => status_at_low_morale(-50),
        },
        6 if player.current_reputation > 1_250 && player.ambition > 15 => 5,
        6 => 6,
        _ => 7,
    }
}

#[derive(Debug, PartialEq, Eq)]
enum LeagueClash {
    None,
    Title,
    Promotion,
}

struct LeagueRanks {
    played: u8,
    rank_fields: [u8; 4],
}

impl LeagueRanks {
    fn from_stats_row(row: &[u8; 118]) -> Self {
        Self {
            played: row[4],
            rank_fields: row[114..118].try_into().unwrap(),
        }
    }

    fn projected_rank(&self) -> f64 {
        let games = f64::from(self.played);
        let weights = if self.played < 25 {
            [
                4.0 - games * 0.120_048_019_207_683_07,
                games * 0.04,
                games * 0.02,
                games * 0.02,
            ]
        } else {
            [1.0, 1.0, 0.5, 0.5]
        };
        self.rank_fields
            .into_iter()
            .zip(weights)
            .map(|(rank, weight)| f64::from(rank) * weight)
            .sum::<f64>()
            / weights.into_iter().sum::<f64>()
    }
}

fn league_clash(
    first: &LeagueRanks,
    second: &LeagueRanks,
    clubs: i16,
    has_promotion: bool,
    promoted: i8,
    extra_promotion_places: i8,
) -> LeagueClash {
    if i16::from(first.rank_fields[1].abs_diff(second.rank_fields[1])) > clubs / 4 {
        return LeagueClash::None;
    }
    let first_projection = first.projected_rank();
    let second_projection = second.projected_rank();
    if f64::from(first.rank_fields[2]) > second_projection
        || f64::from(second.rank_fields[2]) > first_projection
    {
        return LeagueClash::None;
    }
    let clubs = f64::from(clubs);
    if !has_promotion {
        if first_projection < clubs / 3.0 && second_projection < clubs / 3.0 {
            LeagueClash::Title
        } else {
            LeagueClash::None
        }
    } else {
        let cutoff = clubs * 0.2 + f64::from(promoted);
        let is_in_range = |cutoff| first_projection <= cutoff && second_projection <= cutoff;
        if is_in_range(cutoff)
            || (extra_promotion_places != 0
                && is_in_range(cutoff + f64::from(extra_promotion_places)))
        {
            LeagueClash::Promotion
        } else {
            LeagueClash::None
        }
    }
}

pub(super) struct LanguageTable {
    records: Vec<[u8; LANGUAGE_SIZE]>,
}

impl LanguageTable {
    pub(super) fn read(input: &mut (impl Read + Seek), block: Block) -> Result<Option<Self>> {
        if block.size < 12 || block.offset.checked_add(block.size).is_none() {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(block.offset))?;
        let mut counts = [0; 8];
        input.read_exact(&mut counts)?;
        let categories = u32_at(&counts, 4);
        let players_offset = 8 + u64::from(categories) * crate::active_stats::RECORD_SIZE as u64;
        if categories > u32_at(&counts, 0) || players_offset + 4 > block.size {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(block.offset + players_offset))?;
        input.read_exact(&mut counts[..4])?;
        let languages_offset = players_offset
            + 4
            + u64::from(u32_at(&counts, 0)) * PLAYER_STATS_SIZE
            + STATS_SUMMARY_SIZE;
        if languages_offset + 8 > block.size {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(block.offset + languages_offset))?;
        input.read_exact(&mut counts)?;
        let count = u32_at(&counts, 4);
        if count > u32_at(&counts, 0)
            || languages_offset + 8 + u64::from(count) * LANGUAGE_SIZE as u64 > block.size
        {
            return Ok(None);
        }
        let mut records = Vec::new();
        records
            .try_reserve_exact(count as usize)
            .map_err(|_| invalid("Tabela de idiomas grande demais."))?;
        for _ in 0..count {
            let mut record = [0; LANGUAGE_SIZE];
            input.read_exact(&mut record)?;
            records.push(record);
        }
        Ok(Some(Self { records }))
    }

    fn fluency(
        &self,
        staff: i32,
        language: u8,
        club_language: Option<u8>,
        native_languages: [Option<u8>; 2],
        contract_fluency: Option<u8>,
    ) -> u8 {
        if let Some(value) = contract_fluency {
            return value & 0x0f;
        }
        if native_languages
            .into_iter()
            .flatten()
            .any(|native| native == language || Some(native) == club_language)
        {
            return 10;
        }
        self.learned_fluency(staff, language)
    }

    fn learned_fluency(&self, staff: i32, language: u8) -> u8 {
        let mut records = self.records.as_slice();
        while !records.is_empty() {
            // The game's binary search probes the lower midpoint and returns
            // immediately on equality. Several saves contain duplicate keys.
            let mid = (records.len() - 1) / 2;
            let row = &records[mid];
            let ordering = staff.cmp(&i32_at(row, 0)).then_with(|| {
                if language == u8::MAX || row[4] == u8::MAX {
                    Ordering::Equal
                } else {
                    (language as i8).cmp(&(row[4] as i8))
                }
            });
            records = match ordering {
                Ordering::Less => &records[..mid],
                Ordering::Greater => &records[mid + 1..],
                Ordering::Equal => return row[5],
            };
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RecruitmentSelection;

    fn check_interest_shortlists(
        save: &mut Session,
        destination: i32,
        rules: InterestRules,
    ) -> (Vec<i32>, Vec<i32>) {
        let selection = || RecruitmentSelection {
            tactical_slot: None,
            minimum_ca: None,
            maximum_age: None,
            club: Some(destination),
            role: None,
            side: None,
            show_potential: false,
        };
        let ids = |rows: Vec<crate::RecruitmentCandidate<'_>>| {
            rows.into_iter().map(|row| row.id).collect::<Vec<_>>()
        };
        let market = save.recruitment_market(selection()).unwrap();
        assert!(market.interest_available);
        let before = [
            ids(market.bargains),
            ids(market.free_agents),
            ids(market.prospects),
        ];
        let market = save
            .recruitment_market_with_interest(selection(), true)
            .unwrap();
        assert!(!market.interest_incomplete);
        let after = [
            ids(market.bargains),
            ids(market.free_agents),
            ids(market.prospects),
        ];
        let ids = after.iter().flatten().copied().collect::<Vec<_>>();
        assert!(!ids.is_empty());
        assert!(after.iter().all(|rows| rows.len() <= 10));
        for player in ids {
            assert_eq!(
                save.matches_saved_interest(player, destination, rules)
                    .unwrap(),
                Some(true)
            );
        }
        println!("unfiltered={before:?}, interested={after:?}");
        let [before, ..] = before;
        let [after, ..] = after;
        (before, after)
    }

    #[test]
    #[ignore = "requires the local Restructures reference save"]
    fn reads_interest_inputs_from_the_cruzeiro_save() {
        let path = std::env::var_os("CM_INTEREST_CRUZEIRO_SAVE").unwrap();
        let mut save = Session::open(std::path::Path::new(&path)).unwrap();
        let destination = save.managed_clubs().next().unwrap().id;
        assert_eq!(destination, 1902);
        assert_eq!(save.current_date().as_deref(), Some("2027-11-20"));
        assert_eq!(save.interest_fifa_rules, Some(false));
        assert_eq!(
            save.saved_league_clash(65, [1902, 2667], InterestRules::Restructures2627)
                .unwrap(),
            Some(LeagueClash::None)
        );
        let reputation = save
            .saved_destination_reputation(destination)
            .unwrap()
            .unwrap();
        assert!(reputation.city > 0 && reputation.division > 0);
        assert_eq!(
            save.saved_destination_competition(destination).unwrap(),
            Some(-1)
        );
        assert_eq!(
            save.release_queue
                .as_ref()
                .unwrap()
                .0
                .scouted_club_reputation(&mut save.source, destination)
                .unwrap(),
            Some(9_412)
        );
        assert_eq!(
            destination_form_reputation(reputation.division as i16, None, None),
            5_264
        );
        assert_eq!(
            save.saved_club_reputation_with_wealth(destination, 1, InterestRules::Restructures2627)
                .unwrap(),
            Some(9_991)
        );
        println!("cruzeiro={reputation:?}");
        for (known_interested, fluency) in [(31701, 10), (31796, 0), (18170, 0), (8750, 0)] {
            assert_eq!(
                save.saved_manager_reference_for_player(known_interested, destination)
                    .unwrap(),
                Some(5_300)
            );
            let inputs = save
                .saved_interest_opening(known_interested, destination)
                .unwrap()
                .unwrap();
            assert!(inputs.can_evaluate(InterestRules::Restructures2627));
            let prefix = save
                .saved_interest_before_contract(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            assert!(prefix.is_finite() && prefix > 0.0);
            let wage = save
                .saved_normalized_reference_wage(known_interested, destination)
                .unwrap()
                .unwrap();
            assert!(wage.is_finite() && wage > 0.0);
            let role_wage = save
                .saved_role_reference_wage(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            assert!(role_wage.is_finite() && role_wage > 0.0);
            let contract = save
                .saved_moving_contract_factors(known_interested, destination)
                .unwrap()
                .unwrap();
            assert!(contract.destination_manager_loyalty.is_some());
            let score_after_contract = contract.adjust(prefix);
            assert!(score_after_contract.is_finite() && score_after_contract > 0.0);
            let language = save
                .saved_move_language(known_interested, destination)
                .unwrap()
                .unwrap();
            assert_eq!(language.fluency, fluency);
            let language_reputation = save
                .saved_reputation_for_move_language(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            let score_after_language = language.adjust(score_after_contract, language_reputation);
            assert!(score_after_language.is_finite() && score_after_language > 0.0);
            let tenure = save
                .saved_transfer_tenure(known_interested, destination, score_after_language)
                .unwrap()
                .unwrap();
            assert!(tenure.score.is_finite() && tenure.score > 0.0);
            assert!((0.0..=1.0).contains(&tenure.tenure_factor));
            let origin = save
                .saved_origin_language_reputation(known_interested, InterestRules::Restructures2627)
                .unwrap()
                .expect("origin reputation");
            let origin_language = save
                .saved_move_language(known_interested, origin.club.unwrap())
                .unwrap()
                .unwrap();
            let score_after_origin_language =
                tenure.score / origin_language.factor(origin.reputation);
            assert!(score_after_origin_language.is_finite() && score_after_origin_language > 0.0);
            let before_wages = save
                .saved_score_before_wages(
                    known_interested,
                    destination,
                    score_after_language,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            assert!(before_wages.is_finite() && before_wages > 0.0);
            let cap = save
                .saved_maximum_recruitment_wage(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            let reference = save
                .saved_final_reference_wage(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                    cap,
                )
                .unwrap()
                .unwrap();
            let after_wages = save
                .saved_interest_after_wages(
                    known_interested,
                    destination,
                    before_wages,
                    InterestRules::Restructures2627,
                )
                .unwrap()
                .unwrap();
            assert!(passes_search_score(after_wages));
            assert_eq!(cap, 19_115);
            assert_eq!(
                save.saved_recruitment_interest(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap(),
                Some(after_wages)
            );
            println!(
                "player={known_interested}, cap={cap}, reference={reference}, score={after_wages}"
            );
            assert_eq!(
                save.saved_youth_transfer_restricted(
                    known_interested,
                    destination,
                    InterestRules::Restructures2627,
                )
                .unwrap(),
                Some(false)
            );
            println!(
                "player={known_interested}, after_club_factors={score_after_contract}, normalized_wage={wage}, role_wage={role_wage}, language_reputation={language_reputation}, after_language={score_after_language}, tenure={tenure:?}, origin={origin:?}, after_origin={score_after_origin_language}, before_wages={before_wages}, fluency={}",
                language.fluency
            );
        }
        let free_agent = save
            .players
            .iter()
            .find(|player| player.without_club && player.editable && player.birth[8] < 30)
            .unwrap()
            .id;
        let base_wage = save
            .saved_normalized_reference_wage(free_agent, destination)
            .unwrap()
            .unwrap();
        let role_wage = save
            .saved_role_reference_wage(free_agent, destination, InterestRules::Restructures2627)
            .unwrap()
            .unwrap();
        assert!(role_wage.is_finite() && role_wage > 0.0);
        let cap = save
            .saved_maximum_recruitment_wage(
                free_agent,
                destination,
                InterestRules::Restructures2627,
            )
            .unwrap()
            .unwrap();
        let reference = save
            .saved_final_reference_wage(
                free_agent,
                destination,
                InterestRules::Restructures2627,
                cap,
            )
            .unwrap()
            .unwrap();
        assert!(reference.is_finite() && reference > 0.0);
        let score = save
            .saved_recruitment_interest(free_agent, destination, InterestRules::Restructures2627)
            .unwrap()
            .unwrap();
        assert!(score.is_finite());
        println!("free_agent={free_agent}, normalized_wage={base_wage}, role_wage={role_wage}");
        let loaned: Vec<_> = save
            .players
            .iter()
            .filter(|player| player.contracts.loan.is_some() && player.editable)
            .take(25)
            .map(|player| player.id)
            .collect();
        assert_eq!(loaned.len(), 25);
        for player in loaned {
            let inputs = save
                .saved_interest_opening(player, destination)
                .unwrap()
                .unwrap();
            assert!(inputs.loan_contract_index >= 0);
            assert!(!inputs.can_evaluate(InterestRules::Restructures2627));
            assert_eq!(
                save.saved_interest_before_contract(
                    player,
                    destination,
                    InterestRules::Restructures2627
                )
                .unwrap(),
                Some(0.0)
            );
            assert_eq!(
                save.saved_recruitment_interest(
                    player,
                    destination,
                    InterestRules::Restructures2627
                )
                .unwrap(),
                Some(0.0)
            );
        }
        let (before, after) =
            check_interest_shortlists(&mut save, destination, InterestRules::Restructures2627);
        assert_eq!(before.len(), 10);
        assert_eq!(after.len(), 10);
        assert!(before.contains(&20272) && !after.contains(&20272));
        assert!(after.iter().any(|id| !before.contains(id)));
    }

    #[test]
    #[ignore = "requires the local official reference save"]
    fn reads_interest_competition_from_the_arsenal_save() {
        let path = std::env::var_os("CM_INTEREST_ARSENAL_SAVE").unwrap();
        let mut save = Session::open(std::path::Path::new(&path)).unwrap();
        let destination = save.managed_clubs().next().unwrap().id;
        assert_eq!(destination, 514);
        assert_eq!(
            save.saved_destination_competition(destination).unwrap(),
            Some(326)
        );
        assert_eq!(
            save.saved_destination_form(destination, 9_000).unwrap(),
            Some(17_100)
        );
        assert_eq!(
            save.release_queue
                .as_ref()
                .unwrap()
                .0
                .scouted_club_reputation(&mut save.source, destination)
                .unwrap(),
            Some(9_000)
        );
        let candidate = save
            .players
            .iter()
            .find(|player| player.name == "Joe Cole")
            .unwrap()
            .id;
        let cap = save
            .saved_maximum_recruitment_wage(candidate, destination, InterestRules::Official3968)
            .unwrap()
            .unwrap();
        let reference = save
            .saved_final_reference_wage(candidate, destination, InterestRules::Official3968, cap)
            .unwrap()
            .unwrap();
        assert!(cap > 0 && reference.is_finite() && reference > 0.0);
        println!("arsenal candidate={candidate}, cap={cap}, reference={reference}");
        let (before, after) =
            check_interest_shortlists(&mut save, destination, InterestRules::Official3968);
        assert_eq!(before.len(), 6);
        assert_eq!(after, [2477, 10006, 3390]);
    }

    #[test]
    #[ignore = "requires the local official search comparison save"]
    fn matches_player_search_in_the_arsenal_save() {
        let path = std::env::var_os("CM_INTEREST_OFFICIAL_SEARCH_SAVE").unwrap();
        let mut save = Session::open(std::path::Path::new(&path)).unwrap();
        let destination = save.managed_clubs().next().unwrap().id;
        assert_eq!(destination, 514);
        assert_eq!(save.current_date().as_deref(), Some("2001-09-01"));
        let mut mismatches = Vec::new();
        for (id, name, expected) in [
            (1212, "Zema Abbey", true),
            (9505, "Christian Abbiati", false),
            (738, "Ercan Abdullah", false),
            (11684, "Abelardo", false),
            (305, "Sebastián Abreu", true),
            (11572, "Milenko Acimovic", false),
            (3684, "Alberto Acosta", false),
            (3371, "Clarence Acuña", false),
            (3372, "Roberto Miguel Acuña", false),
            (12688, "Adaílton", true),
            (9509, "Daniele Adani", false),
            (1057, "Joe Cole", true),
        ] {
            assert_eq!(save.player(id).unwrap().name, name);
            let score = save
                .saved_recruitment_interest(id, destination, InterestRules::Official3968)
                .unwrap();
            if id == 738 {
                assert!((score.unwrap() - 1.682_331_431_732_3).abs() < 1e-12);
            }
            if score.map(passes_search_score) != Some(expected) {
                mismatches.push((id, name, expected, score));
            }
        }
        assert!(
            mismatches.is_empty(),
            "Game and save differ for {mismatches:?}"
        );
    }

    #[test]
    #[ignore = "requires a local save and scores captured during its in-game search"]
    fn compares_saved_interest_against_recorded_game_scores() {
        use std::collections::BTreeMap;
        let path = std::env::var_os("CM_INTEREST_TRACE_SAVE").unwrap();
        let trace = std::env::var_os("CM_INTEREST_TRACE_SCORES").unwrap();
        let mut save = Session::open(std::path::Path::new(&path)).unwrap();
        let destination = save.managed_clubs().next().unwrap().id;
        let rules = save.recruitment_interest_rules().unwrap();
        let trace = std::fs::read_to_string(trace).unwrap();
        let mut native = BTreeMap::new();
        for row in trace.lines().filter_map(|row| row.strip_prefix("player ")) {
            let (id, score) = row.split_once(' ').unwrap();
            let id = id.parse::<i32>().unwrap();
            let score = score.parse::<f64>().unwrap();
            assert!(score.is_finite());
            assert!(native.insert(id, score).is_none(), "Repeated player {id}");
        }
        assert!(!native.is_empty());
        let mut counts = [[0usize; 4]; 3];
        let mut differences = Vec::new();
        for (id, expected) in native {
            let player = save.player(id).unwrap();
            let group = if player.contracts.loan.is_some() {
                2
            } else {
                usize::from(player.club_id.is_none())
            };
            let actual = save
                .saved_recruitment_interest(id, destination, rules)
                .unwrap();
            let expected_interest = passes_search_score(expected);
            counts[group][0] += 1;
            counts[group][1] += usize::from(expected_interest);
            match actual.map(passes_search_score) {
                Some(value) if value == expected_interest => {}
                Some(_) => counts[group][2] += 1,
                None => counts[group][3] += 1,
            }
            if actual.map(passes_search_score) != Some(expected_interest) {
                differences.push((id, expected, actual));
            }
        }
        println!("Club {destination}, date {:?}", save.current_date());
        println!(
            "Contracted, free, loaned [scored, interested, different, unavailable]: {counts:?}"
        );
        for (id, expected, actual) in &differences {
            println!(
                "{id}, {}, expected={expected:.10}, actual={actual:?}",
                save.player(*id).unwrap().name
            );
        }
        assert!(
            differences.is_empty(),
            "{} different or unavailable decisions",
            differences.len()
        );
    }

    #[test]
    fn search_includes_exact_reputation_and_interest_boundaries() {
        assert!(within_search_reputation(9_000, 4_000));
        assert!(!within_search_reputation(9_001, 4_000));
        assert!(within_search_reputation(i16::MAX, i16::MAX));
        assert!(passes_search_score(3.15));
        assert!(!passes_search_score(3.15_f64.next_down()));
    }

    #[test]
    fn restructures_checks_the_temporary_contract_link_before_scoring() {
        let inputs = |loan_contract_index, has_future_transfer, general_flags| OpeningInputs {
            player_world_reputation: 5_000,
            destination_reputation: 4_000,
            has_player_nation: true,
            has_destination_nation: true,
            has_future_transfer,
            loan_contract_index,
            general_flags,
        };
        assert!(inputs(0, false, 0).can_evaluate(InterestRules::Official3968));
        assert!(!inputs(0, false, 0).can_evaluate(InterestRules::Restructures2627));
        assert!(inputs(-1, false, 0).can_evaluate(InterestRules::Restructures2627));
        assert!(!inputs(-1, true, 0).can_evaluate(InterestRules::Official3968));
        assert!(!inputs(-1, false, 0x20).can_evaluate(InterestRules::Restructures2627));
    }

    #[test]
    fn interest_nationality_groups_keep_the_games_primary_and_secondary_rules() {
        let nation = |id, code| InterestNation { id, code };
        let australia = nation(11, *b"AUS");
        let brazil = nation(27, *b"BRA");
        let new_zealand = nation(134, *b"NZL");
        let italy = nation(95, *b"ITA");
        let ukraine = nation(200, *b"UKR");
        let england = nation(61, *b"ENG");
        let ireland = nation(93, *b"IRL");
        let foreign = |destination, primary, second| {
            counts_as_foreign(destination, [Some(primary), second], true, false, None)
        };
        assert!(!foreign(australia, new_zealand, None));
        assert!(foreign(australia, brazil, Some(new_zealand)));
        assert!(!foreign(australia, brazil, Some(australia)));
        assert!(!foreign(england, brazil, Some(ireland)));
        assert!(!foreign(italy, ukraine, None));
        assert!(foreign(italy, brazil, Some(ukraine)));

        let portugal = nation(150, *b"POR");
        let old_contract = Date::parse("2001-12-31").ok();
        let cutoff = Date::parse("2002-01-01").ok();
        assert!(!counts_as_foreign(
            portugal,
            [Some(brazil), None],
            true,
            false,
            old_contract
        ));
        assert!(counts_as_foreign(
            portugal,
            [Some(brazil), None],
            true,
            false,
            cutoff
        ));
        assert!(counts_as_foreign(
            portugal,
            [Some(brazil), None],
            true,
            true,
            old_contract
        ));
    }

    #[test]
    fn starting_score_uses_the_games_contract_and_free_agent_branches() {
        let today = Date::parse("2027-11-20").unwrap();
        let last_joined = Date::parse("2027-10-21").unwrap();
        let end = Date::parse("2027-12-20").unwrap();
        assert_eq!(starting_score(today, InitialStatus::Contracted), 2.75);
        assert_eq!(
            starting_score(today, InitialStatus::WithoutContractClub { last_joined }),
            3.75
        );
        assert!(
            (starting_score(today, InitialStatus::ScheduledContract { end }) - 2.86).abs() < 1e-12
        );
        let last_joined = Date::parse("2027-01-01").unwrap();
        assert_eq!(
            starting_score(today, InitialStatus::WithoutContractClub { last_joined }),
            14.75
        );
    }

    #[test]
    fn club_preferences_change_the_score_at_the_games_personality_boundaries() {
        assert_eq!(
            apply_club_preferences(4.0, false, Some(25), false, false),
            8.0
        );
        assert_eq!(
            apply_club_preferences(4.0, false, Some(26), false, false),
            6.0
        );
        assert_eq!(
            apply_club_preferences(4.0, false, Some(45), false, false),
            6.0
        );
        assert_eq!(
            apply_club_preferences(4.0, false, Some(46), false, false),
            5.0
        );
        let score = apply_club_preferences(4.0, true, Some(46), true, true);
        assert!((score - 2.475).abs() < 1e-12);
    }

    #[test]
    fn derby_and_league_clash_are_applied_separately_unless_the_pair_has_its_own_rule() {
        let relationships =
            |paired_glasgow_clubs, balkans_multiplier, destination_is_italian| ClubRelationship {
                paired_glasgow_clubs,
                balkans_multiplier,
                derby: true,
                same_league_clash: true,
                destination_is_italian,
            };
        assert_eq!(relationships(true, 1.0, false).adjust(4.0, 5), 0.02);
        assert_eq!(relationships(false, 0.05, false).adjust(4.0, 5), 0.2);
        assert_eq!(relationships(false, 1.0, true).adjust(4.0, 5), 3.24);
        assert!((relationships(false, 1.0, false).adjust(4.0, 5) - 0.024).abs() < 1e-12);
    }

    #[test]
    fn manager_preferences_preserve_the_direction_of_the_move() {
        let good_move = ManagerPreferences {
            likes_destination: true,
            dislikes_destination: false,
            likes_source: false,
            dislikes_source: true,
        };
        assert_eq!(good_move.adjust(2.75), 11.0);
        let bad_move = ManagerPreferences {
            likes_destination: false,
            dislikes_destination: true,
            likes_source: true,
            dislikes_source: false,
        };
        assert_eq!(bad_move.adjust(2.0), 0.33);
    }

    #[test]
    fn moving_contract_combines_role_and_international_caps_in_game_order() {
        let context = |current_role, player_age| MovingContractFactors {
            contract_sentiment: Some(0),
            destination_manager_loyalty: Some(20),
            current_role,
            contract_move_flag: true,
            player_age,
            capped_international: true,
        };
        assert_eq!(context(4, 24).adjust(1.0), 14.4);
        assert_eq!(context(4, 32).adjust(1.0), 3.6);
        assert_eq!(context(6, 24).adjust(1.0), 8.8);
        assert_eq!(context(7, 30).adjust(1.0), 14.0);
    }

    #[test]
    fn destination_reputation_accounts_for_the_city_and_division() {
        assert_eq!(
            DestinationReputation::new(7_500, 35_000, Some(0), Some(12), 2),
            DestinationReputation {
                city: 3_750,
                division: 6_750,
                economy: 4,
            }
        );
        assert_eq!(
            DestinationReputation::new(7_500, 35_001, Some(4), Some(12), 0),
            DestinationReputation {
                city: 2_142,
                division: 7_500,
                economy: 9,
            }
        );
        assert_eq!(
            DestinationReputation::new(7_500, 35_001, Some(6), None, 1),
            DestinationReputation {
                city: 3_000,
                division: 7_500,
                economy: 1,
            }
        );
    }

    #[test]
    fn a_move_to_a_weaker_club_accounts_for_the_contract_and_economy() {
        let mut comparison = MoveReputationComparison {
            destination: 4_000,
            origin: 5_000,
            player_reputations: [5_500, 6_000, 6_500],
            club_reputation: 6_000,
            ambition: 10,
            contract_flags: 0x10,
        };
        let adjusted = comparison.adjust(TransferTenure::for_listed_player(3.5, None));
        assert!((adjusted - 3.5 * (30.0_f64 / 31.0).powi(2)).abs() < 1e-12);
        assert_eq!(comparison.player_factor(), 1.0);
        comparison.contract_flags = 0;
        assert!(comparison.adjust(TransferTenure::for_listed_player(3.5, None)) < adjusted);
        let origin = DestinationReputation {
            city: 8_000,
            division: 8_000,
            economy: 1,
        };
        let destination = DestinationReputation {
            city: 4_000,
            division: 4_000,
            economy: 4,
        };
        assert_eq!(
            adjust_economic_move(4.0, &origin, &destination, true, false),
            0.5
        );
        assert_eq!(
            adjust_economic_move(4.0, &origin, &destination, false, false),
            0.1
        );
        assert_eq!(
            adjust_economic_move(4.0, &origin, &origin, false, true),
            1.6
        );
    }

    #[test]
    fn recent_club_arrivals_and_transfer_listings_follow_distinct_rules() {
        assert_eq!(TransferTenure::for_free_agent(2.0).score, 3.5);
        assert_eq!(
            TransferTenure::for_listed_player(0.3, Some(true)).score,
            1.75
        );
        assert_eq!(
            TransferTenure::for_listed_player(0.6, Some(true)).score,
            2.0
        );
        assert_eq!(
            TransferTenure::for_listed_player(0.6, Some(false)).score,
            1.5
        );
        assert_eq!(
            TransferTenure::for_listed_player(2.0, None).tenure_factor,
            1.0
        );
        assert_eq!(
            TransferTenure::for_contracted_player(3.5, None, 269, 10, 0).score,
            0.0
        );
        assert_eq!(
            TransferTenure::for_contracted_player(3.5, None, 270, 10, 0).tenure_factor,
            0.675
        );
        assert_eq!(
            TransferTenure::for_contracted_player(3.5, None, 100, 10, 0x10).tenure_factor,
            0.25
        );
        assert_eq!(
            TransferTenure::for_contracted_player(3.5, None, 900, 10, 0).tenure_factor,
            1.0
        );
    }

    #[test]
    fn young_players_need_language_fluency_to_move_between_continents() {
        let language = MoveLanguage {
            fluency: 4,
            same_continent: false,
            age: 17,
        };
        assert_eq!(language.adjust(3.5, 6_000), 0.0);
        let language = MoveLanguage {
            age: 18,
            ..language
        };
        assert!((language.adjust(3.5, 6_000) - 2.1).abs() < 1e-12);
        assert!((language.adjust(3.5, 9_000) - 2.3875).abs() < 1e-12);
        let language = MoveLanguage {
            fluency: 10,
            ..language
        };
        assert_eq!(language.adjust(3.5, 6_000), 4.2);
    }

    #[test]
    fn destination_form_uses_the_active_competition_and_early_rank() {
        let competition = Some((13, false));
        assert_eq!(
            destination_form_reputation(6_580, competition, Some((0, 3))),
            9_828
        );
        assert_eq!(
            destination_form_reputation(6_580, competition, Some((34, 3))),
            7_800
        );
        assert_eq!(
            destination_form_reputation(6_580, competition, Some((0, 17))),
            7_800
        );
        assert_eq!(
            destination_form_reputation(6_580, Some((13, true)), None),
            15_000
        );
        assert_eq!(destination_form_reputation(6_580, None, None), 5_264);
        assert_eq!(destination_form_reputation(9_000, None, None), 7_000);
    }

    #[test]
    fn destination_reputation_weights_manager_and_wealth_independently() {
        assert_eq!(destination_manager_reputation(7_000, None), 7_000);
        assert_eq!(
            destination_manager_reputation(7_000, Some([4_000; 3])),
            5_200
        );
        assert_eq!(
            destination_manager_reputation(7_000, Some([5_000; 3])),
            7_000
        );
        assert_eq!(
            destination_manager_reputation(7_000, Some([6_000; 3])),
            7_700
        );
        assert_eq!(
            destination_manager_reputation(7_000, Some([10_000; 3])),
            8_500
        );
        assert_eq!(weighted_club_reputation(2_000, 1, Some(1), 2_000), 2_750);
        assert_eq!(weighted_club_reputation(4_000, 1, Some(2), 8_000), 6_700);
        assert_eq!(weighted_club_reputation(4_000, 4, Some(2), 8_000), 5_400);
    }

    #[test]
    fn interest_weights_use_contract_flags_before_scaling_club_reputation() {
        let weights = DestinationWeights::for_search(10, 10, 0);
        assert_eq!(weights.form, 1.1);
        assert_eq!(weights.division, 1.0);
        assert_eq!(weights.city, 0.9);
        assert_eq!(weights.combine(6_000, 6_000, 6_000, 6_000, 6_000), 6_000);
        let weights = DestinationWeights::for_search(10, 10, 0x11);
        assert_eq!(weights.form, 1.5_f32 * 1.1_f32);
        assert_eq!(weights.division, 1.5);
        let weights = DestinationWeights::for_search(10, 10, 0x110);
        assert_eq!(weights.division, 2.25);
        assert_eq!(scale_language_reputation(6_000, 1, false, false), 9_000);
        assert_eq!(scale_language_reputation(6_000, 2, false, false), 4_500);
        assert_eq!(scale_language_reputation(6_000, 2, true, false), 9_000);
        assert_eq!(scale_language_reputation(6_000, 3, true, true), 1_500);
    }

    #[test]
    fn wage_check_applies_its_lower_score_and_affordability_boundaries() {
        let offer = |maximum_wage, current| {
            Some(WageOffer {
                default_wage: 100.0,
                maximum_wage,
                current,
            })
        };
        assert_eq!(
            apply_wage_check(1.75_f64.next_down(), None),
            1.75_f64.next_down()
        );
        assert_eq!(apply_wage_check(1.75, None), 0.0);
        assert_eq!(apply_wage_check(3.5, offer(64, None)), 0.0);
        assert_eq!(apply_wage_check(3.5, offer(65, None)), 0.1);
        assert_eq!(apply_wage_check(3.5, offer(70, None)), 2.45_f64.next_down());
        assert_eq!(apply_wage_check(3.5, offer(100, None)), 3.5);
    }

    #[test]
    fn wage_check_uses_contract_flags_and_the_direction_of_the_move() {
        let wage = |source_is_destination, contract_flags, transfer_listed_or_requested| {
            apply_wage_check(
                3.5,
                Some(WageOffer {
                    default_wage: 100.0,
                    maximum_wage: 100,
                    current: Some(CurrentWage {
                        weekly: 200,
                        source_is_destination,
                        contract_flags,
                        transfer_listed_or_requested,
                        morale: 0,
                        contract_sentiment: 0,
                    }),
                }),
            )
        };
        assert_eq!(wage(true, 0, false), 7.0);
        assert_eq!(wage(false, 0, false), 1.75);
        assert_eq!(wage(false, 0x100, false), 2.625);
        assert_eq!(wage(false, 0x100, true), 3.5);
    }

    fn reference_player() -> ReferenceWagePlayer {
        ReferenceWagePlayer {
            staff_id: 500,
            age: 30,
            current_ability: 120,
            potential_ability: 120,
            home_reputation: 6_000,
            current_reputation: 6_000,
            world_reputation: 6_000,
            goalkeeper: 1,
            sweeper: 1,
            defender: 1,
            defensive_midfielder: 1,
            midfielder: 1,
            attacking_midfielder: 1,
            attacker: 20,
            ambition: 10,
            loyalty: 10,
        }
    }

    #[test]
    fn base_wage_uses_position_reputation_and_the_source_region() {
        let player = reference_player();
        let market = |outside_region| ReferenceWageMarket {
            can_increase_for_a_move: false,
            boosted_league: false,
            outside_region,
        };
        assert_eq!(player.positional_coefficient(1), 55_000.0);
        assert_eq!(player.positional_coefficient(5), 11_000.0);
        assert_eq!(player.initial_wage(1, 1_000, market(false)), 19_800.0);
        assert_eq!(player.initial_wage(1, 1_000, market(true)), 21_829.5);
    }

    #[test]
    fn reference_wage_applies_the_destination_and_position_ceilings() {
        let player = reference_player();
        let destination = |band, economy| ReferenceWageDestination {
            reputation: 0,
            reputation_band: band,
            economic_band: economy,
            club_level: 0,
            uses_higher_ceilings: false,
            boosted_league: false,
        };
        assert_eq!(
            player.adjust_wage_for_destination(50_000.0, destination(3, 2)),
            7_500.0
        );
        assert_eq!(
            player.adjust_wage_for_destination(100_000.0, destination(15, 1)),
            53_875.0
        );
        assert_eq!(
            player.adjust_wage_for_destination(200_000.0, destination(80, 1)),
            160_000.0
        );
    }

    #[test]
    fn reference_wage_scales_the_players_world_reputation_against_the_club_band() {
        let player = ReferenceWagePlayer {
            world_reputation: 1_000,
            ..reference_player()
        };
        let destination = ReferenceWageDestination {
            reputation: 2_499,
            reputation_band: 5,
            economic_band: 2,
            club_level: 0,
            uses_higher_ceilings: false,
            boosted_league: false,
        };
        assert_eq!(
            player.adjust_wage_for_destination(2_695.0, destination),
            1_718.062_5
        );
    }

    #[test]
    fn reference_wage_has_distinct_unattached_and_minimum_wage_rules() {
        assert_eq!(adjust_unattached_wage(1_000.0, 0, false), 1_375.0);
        assert_eq!(adjust_unattached_wage(1_000.0, 30, false), 1_000.0);
        assert_eq!(adjust_unattached_wage(1_000.0, 0, true), 925.0);
        assert_eq!(minimum_reference_wage(74.0, 1, 0, 19), 75.0);
        assert_eq!(minimum_reference_wage(75.0, 1, 0, 19), 100.0);
        assert_eq!(minimum_reference_wage(49.0, 2, 2_250, 19), 50.0);
        assert_eq!(minimum_reference_wage(49.0, 2, 2_251, 19), 75.0);
    }

    #[test]
    fn key_player_role_averages_low_demands_with_the_reputation_floor() {
        assert_eq!(
            adjust_key_player_wage(2_000.0, 19, 1, 6_000, false, 0),
            6_400.0
        );
        assert_eq!(
            adjust_key_player_wage(2_000.0, 24, 1, 6_000, true, 0),
            14_500.0
        );
        assert_eq!(
            adjust_key_player_wage(30_000.0, 24, 2, 2_000, true, 0x10),
            20_100.0
        );
        assert_eq!(
            adjust_key_player_wage(0.0, 19, 1, 1, false, 0),
            2.172_381_3e-23_f32
        );
    }

    #[test]
    fn wage_wealth_thresholds_include_the_restructures_balance_patch() {
        let official = InterestRules::Official3968;
        let restructured = InterestRules::Restructures2627;
        assert_eq!(wage_wealth_band(20_000_001, 6_000, false, official), 2);
        assert_eq!(wage_wealth_band(20_000_000, 6_000, false, official), 1);
        assert_eq!(wage_wealth_band(-2_250_000, 6_000, false, official), 0);
        assert_eq!(wage_wealth_band(-2_250_001, 6_000, false, official), -1);
        assert_eq!(wage_wealth_band(20_000_001, 6_000, true, official), 0);
        let balance = 2_794_967_296;
        assert_eq!(wage_wealth_band(balance, 6_000, false, official), 2);
        assert_eq!(wage_wealth_band(balance, 6_000, false, restructured), 2);
        assert_eq!(
            wage_wealth_band(balance - 4_294_967_296, 6_000, false, restructured),
            -2
        );
    }

    #[test]
    fn maximum_offer_uses_saved_limits_and_the_market_for_a_first_team_player() {
        let player = WageCapPlayer {
            age: 25,
            current_ability: 150,
            current_reputation: 6_000,
            world_reputation: 6_000,
            has_international_caps: false,
        };
        let market = WageMarket {
            wealth: 1,
            scouted: 9_000,
            stock_market: false,
            increased_domestic_limits: true,
            basque_market: false,
        };
        assert_eq!(market.role_limit(9_000), 74_000);
        let finance = super::super::club_profile::InterestFinances {
            reputation: 9_000,
            balance: 15_679_358,
            wage_reference: 80_000,
            wage_limit: 93_975,
        };
        assert_eq!(
            player.maximum_offer(finance, 1, 5_000, None, None, Some(market)),
            81_397
        );
    }

    #[test]
    fn maximum_wage_applies_club_type_before_financial_bounds() {
        assert_eq!(finish_maximum_wage(2_200, 100, 20_000, 1, 2_249), 2_120);
        assert_eq!(finish_maximum_wage(2_200, 100, 20_000, 1, 2_250), 2_200);
        assert_eq!(finish_maximum_wage(2_000, 100, 20_000, 2, 2_749), 1_260);
        assert_eq!(finish_maximum_wage(2_000, 100, 20_000, 2, 2_750), 1_500);
        assert_eq!(finish_maximum_wage(2_000, 100, 90, 2, 2_750), 100);
        assert_eq!(finish_maximum_wage(2_000, 100, 20_000, 3, 2_750), 0);
    }

    #[test]
    fn human_club_wage_limits_use_ability_reputation_caps_and_age() {
        let player = WageCapPlayer {
            age: 35,
            current_ability: 119,
            current_reputation: 5_250,
            world_reputation: 3_750,
            has_international_caps: true,
        };
        assert_eq!(player.human_club_limit(1), 37_500);
        assert_eq!(player.human_club_limit(4), 32_500);
        assert_eq!(player.soften_existing_limit(37_499, 1), 37_499);
        assert_eq!(player.soften_existing_limit(47_500, 1), 38_500);
        let player = WageCapPlayer {
            current_reputation: 7_250,
            world_reputation: 6_749,
            ..player
        };
        assert_eq!(player.human_club_limit(1), 125_000);
        assert_eq!(
            WageCapPlayer {
                world_reputation: 6_750,
                ..player
            }
            .human_club_limit(1),
            175_000
        );
    }

    #[test]
    fn deserved_squad_status_uses_the_contract_role_and_boundary_values() {
        let role = |role: u8, age, morale, ambition, world_reputation, current_reputation| {
            deserved_squad_status(
                SquadStatusPlayer {
                    age,
                    ambition,
                    loyalty: 10,
                    world_reputation,
                    current_reputation,
                },
                Some(SquadStatusContract {
                    kind: 2,
                    role_and_language: (role << 4) | 9,
                    morale,
                }),
            )
        };
        assert_eq!(role(2, 23, 76, 16, 5_951, 0), 2);
        assert_eq!(role(2, 24, 76, 16, 5_950, 0), 2);
        assert_eq!(role(2, 24, 76, 16, 5_951, 0), 1);
        assert_eq!(role(4, 33, 66, 0, 0, 0), 3);
        assert_eq!(role(4, 34, 66, 0, 0, 0), 2);
        assert_eq!(role(4, 24, -30, 0, 0, 0), 7);
        assert_eq!(role(5, 24, -30, 6, 0, 1_251), 5);
        assert_eq!(role(5, 24, -30, 5, 0, 1_251), 6);
        assert_eq!(role(6, 24, -50, 0, 0, 0), 7);
        assert_eq!(role(6, 24, -49, 0, 0, 0), 4);
    }

    #[test]
    fn league_clash_uses_both_projections_and_promotion_places() {
        let rank = |played, fields: [u8; 4]| {
            let mut row = [0; 118];
            row[4] = played;
            row[114..118].copy_from_slice(&fields);
            LeagueRanks::from_stats_row(&row)
        };
        let leader = rank(25, [3, 2, 2, 2]);
        let rival = rank(25, [4, 3, 2, 3]);
        assert_eq!(
            league_clash(&leader, &rival, 20, false, 0, 0),
            LeagueClash::Title
        );
        let distant = rank(25, [4, 8, 2, 3]);
        assert_eq!(
            league_clash(&leader, &distant, 20, false, 0, 0),
            LeagueClash::None
        );

        let first = rank(30, [7, 7, 7, 7]);
        let second = rank(30, [7, 7, 7, 7]);
        assert_eq!(
            league_clash(&first, &second, 20, true, 2, 0),
            LeagueClash::None
        );
        assert_eq!(
            league_clash(&first, &second, 20, true, 2, 1),
            LeagueClash::Promotion
        );
        let early = rank(0, [1, 2, 3, 4]);
        assert_eq!(early.projected_rank(), 1.0);
        assert_eq!(rank(25, [1, 2, 3, 4]).projected_rank(), 6.5 / 3.0);
    }
    use std::io::Cursor;

    fn stats_block(rows: &[(i32, u8, u8)], capacity: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; crate::active_stats::RECORD_SIZE]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; PLAYER_STATS_SIZE as usize]);
        bytes.extend([0; STATS_SUMMARY_SIZE as usize]);
        bytes.extend(capacity.to_le_bytes());
        bytes.extend((rows.len() as u32).to_le_bytes());
        for &(staff, code, fluency) in rows {
            bytes.extend(staff.to_le_bytes());
            bytes.extend([code, fluency]);
        }
        bytes
    }

    #[test]
    fn language_lookup_preserves_the_games_duplicate_selection() {
        let mut bytes = stats_block(&[(135, 8, 2), (135, 8, 1), (135, 9, 4)], 4);
        bytes.extend(136_i32.to_le_bytes());
        bytes.extend([8, 10]);
        let mut stored = vec![0; 16];
        let block = Block {
            offset: stored.len() as u64,
            size: bytes.len() as u64,
        };
        stored.extend(bytes);

        let table = LanguageTable::read(&mut Cursor::new(stored), block)
            .unwrap()
            .unwrap();
        assert_eq!(table.learned_fluency(135, 8), 1);
        assert_eq!(table.learned_fluency(135, 9), 4);
        assert_eq!(table.learned_fluency(136, 8), 0);
        assert_eq!(table.fluency(135, 8, None, [None, Some(8)], None), 10);
        assert_eq!(
            table.fluency(135, 8, Some(9), [Some(9), None], Some(0x24)),
            4
        );
        assert_eq!(table.fluency(135, 8, Some(9), [Some(9), None], None), 10);
    }

    #[test]
    fn language_table_rejects_counts_outside_the_block() {
        let bytes = stats_block(&[(135, 8, 2)], 1);
        let block = Block {
            offset: 0,
            size: bytes.len() as u64 - 1,
        };
        assert!(
            LanguageTable::read(&mut Cursor::new(bytes), block)
                .unwrap()
                .is_none()
        );
    }
}
