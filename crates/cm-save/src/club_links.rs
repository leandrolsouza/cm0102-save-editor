use super::{Club, Session};
use crate::{Result, invalid};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    path::Path,
};

const CONFIG_LIMIT: u64 = 256 * 1024;
const OFFICIAL_PAIRS: &str = include_str!("official_club_pairs.tsv");

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct LinkedTeam {
    pub partner: i32,
    pub is_senior: bool,
}

fn read_config(path: &Path) -> Result<String> {
    let file = File::open(path).map_err(|error| {
        invalid(format!(
            "Não foi possível ler {} na instalação escolhida ({error}).",
            path.file_name().unwrap_or_default().to_string_lossy()
        ))
    })?;
    let mut data = Vec::new();
    file.take(CONFIG_LIMIT + 1).read_to_end(&mut data)?;
    if data.len() as u64 > CONFIG_LIMIT || data.contains(&0) {
        return Err(invalid("Arquivo de vínculos da instalação inválido."));
    }
    Ok(match String::from_utf8(data) {
        Ok(text) => text,
        Err(error) => error.into_bytes().into_iter().map(char::from).collect(),
    })
}

fn config_rows(config: &str) -> impl Iterator<Item = &str> {
    config
        .trim_start_matches('\u{feff}')
        .lines()
        .map(|line| {
            line.split_once("//")
                .map_or(line, |(content, _)| content)
                .trim()
        })
        .filter(|line| !line.is_empty())
}

fn split_row(row: &str) -> Option<(&str, &str)> {
    let (key, value) = row.split_once(';')?;
    Some((key.trim(), value.trim()))
}

fn key(raw: &str) -> Option<u32> {
    u32::from_str_radix(
        raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X"))?,
        16,
    )
    .ok()
}

fn parse_names(names: &str) -> Result<HashMap<u32, &str>> {
    let bad_config = || invalid("A lista de nomes de clubes da instalação é inválida.");
    let mut names_by_key = HashMap::new();
    for row in config_rows(names) {
        let (raw, name) = split_row(row).ok_or_else(bad_config)?;
        if name.is_empty()
            || names_by_key
                .insert(key(raw).ok_or_else(bad_config)?, name)
                .is_some()
        {
            return Err(bad_config());
        }
    }
    Ok(names_by_key)
}

pub(super) fn installation_club_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

fn clubs_by_name(
    clubs: &[Club],
    name_key: impl Fn(&str) -> String,
) -> HashMap<String, Option<&Club>> {
    let mut clubs_by_name = HashMap::<String, Option<&Club>>::new();
    for club in clubs {
        clubs_by_name
            .entry(name_key(&club.name))
            .and_modify(|entry| *entry = None)
            .or_insert(Some(club));
    }
    clubs_by_name
}

fn supported_pair(a: &Club, b: &Club) -> bool {
    a.id != b.id
        && a.nation >= 0
        && a.nation == b.nation
        && [a, b]
            .into_iter()
            .all(|club| club.indexed && club.has_linked_team)
}

fn pair_entries(a: &Club, b: &Club) -> [(i32, LinkedTeam); 2] {
    [(a.id, b.id, true), (b.id, a.id, false)]
        .map(|(id, partner, is_senior)| (id, LinkedTeam { partner, is_senior }))
}

pub(super) fn is_official_link_name(name: &str) -> bool {
    let name = name.to_lowercase();
    OFFICIAL_PAIRS
        .lines()
        .flat_map(|pair| pair.split(['\t', '|']))
        .any(|alias| alias.to_lowercase() == name)
}

pub(super) fn official_links(clubs: &[Club]) -> HashMap<i32, LinkedTeam> {
    let clubs = clubs_by_name(clubs, str::to_lowercase);
    let find = |aliases: &str| {
        let mut found = None;
        for alias in aliases.split('|') {
            if let Some(entry) = clubs.get(&alias.to_lowercase()) {
                let club = (*entry)?;
                if found.is_some_and(|other: &Club| other.id != club.id) {
                    return None;
                }
                found = Some(club);
            }
        }
        found
    };
    let mut links = HashMap::new();
    for pair in OFFICIAL_PAIRS.lines() {
        if let Some((senior, junior)) = pair.split_once('\t')
            && let (Some(senior), Some(junior)) = (find(senior), find(junior))
            && supported_pair(senior, junior)
        {
            links.extend(pair_entries(senior, junior));
        }
    }
    links
}

fn resolve(
    clubs: &[Club],
    names_by_key: &HashMap<u32, &str>,
    pairs: &str,
) -> Result<(HashMap<i32, LinkedTeam>, bool)> {
    let bad_config = || invalid("A lista de clubes e vínculos da instalação é inválida.");
    let clubs_by_name = clubs_by_name(clubs, installation_club_name_key);
    let mut paired_keys = HashSet::new();
    let mut links = HashMap::new();
    for row in config_rows(pairs) {
        let (senior, junior) = split_row(row).ok_or_else(bad_config)?;
        let keys = [key(senior), key(junior)];
        let mut candidates = [None; 2];
        for (candidate, raw) in candidates.iter_mut().zip(keys) {
            let raw = raw.ok_or_else(bad_config)?;
            let name = names_by_key.get(&raw).ok_or_else(bad_config)?;
            if !paired_keys.insert(raw) {
                return Err(bad_config());
            }
            *candidate = clubs_by_name.get(&name.to_lowercase()).copied().flatten();
        }
        let [Some(a), Some(b)] = candidates else {
            continue;
        };
        if !supported_pair(a, b) {
            continue;
        }
        for (id, link) in pair_entries(a, b) {
            if links.insert(id, link).is_some() {
                return Err(invalid(
                    "A instalação atribui mais de um vínculo ao mesmo clube.",
                ));
            }
        }
    }
    let has_names = names_by_key.values().any(|name| {
        clubs_by_name
            .get(&name.to_lowercase())
            .is_some_and(|club| club.is_some_and(|club| club.indexed))
    });
    Ok((links, has_names))
}

impl Session {
    pub(super) fn linked_team(&self, id: i32) -> Option<&LinkedTeam> {
        self.official_club_links
            .get(&id)
            .or_else(|| self.club_links.get(&id))
    }

    pub fn detect_club_links(&mut self, save_path: &Path) -> Option<usize> {
        save_path
            .parent()?
            .ancestors()
            .find_map(|folder| self.load_club_links(folder).ok())
    }

    pub fn load_club_links(&mut self, installation: &Path) -> Result<usize> {
        let data = installation.join("Data");
        let data = if data.is_dir() {
            data.as_path()
        } else {
            installation
        };
        let names = read_config(&data.join("clubs_9cf.cfg"))?;
        let pairs = read_config(&data.join("main_b_team_links.cfg"))?;
        let names = parse_names(&names)?;
        let (resolved, has_names) = resolve(&self.clubs, &names, &pairs)?;
        if resolved.is_empty() && !(has_names && self.club_profiles.uses_installation_club_names())
        {
            return Err(invalid(
                "Nenhum vínculo da instalação corresponde aos clubes deste save.",
            ));
        }
        if self.squad_edits.keys().any(|&id| {
            let player = &self.players[self.player_lookup[&id]];
            self.pending_linked_destination(player).is_some()
                && player.club_id.is_some_and(|club| {
                    !self.official_club_links.contains_key(&club)
                        && self.club_links.get(&club) != resolved.get(&club)
                })
        }) {
            return Err(invalid(
                "Desfaça os remanejamentos vinculados antes de carregar outra configuração.",
            ));
        }
        if self.club_profiles.managers.as_ref().is_some_and(|market| {
            self.club_links.iter().any(|(id, link)| {
                resolved.get(id) != Some(link) && market.incoming_manager(*id).is_some()
            })
        }) {
            return Err(invalid(
                "Desfaça a troca de treinadores antes de carregar outra configuração de vínculos.",
            ));
        }
        if self.club_links.iter().any(|(id, link)| {
            !self.official_club_links.contains_key(id)
                && resolved.get(id) != Some(link)
                && (self.club_profiles.has_staff_role_exchange(*id)
                    || self.club_profiles.has_chairman_swap(*id))
        }) {
            return Err(invalid(
                "Desfaça a edição de cargos antes de carregar outra configuração de vínculos.",
            ));
        }
        let count = resolved.len() / 2;
        self.club_profiles
            .set_installation_club_names(names.into_values())?;
        self.club_links = resolved;
        Ok(count)
    }
}
