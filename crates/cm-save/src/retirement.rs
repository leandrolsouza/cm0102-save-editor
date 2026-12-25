use super::{
    Block, BufReader, Date, File, HashMap, Index, LINK_SIZE, Patch, Player, Read, Result, Seek,
    SeekFrom, Session, Write, i32_at, invalid, visit_rows,
};

const SIZE: usize = 26;
pub(super) type Forecasts = HashMap<i32, Option<Record>>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Record {
    date: Date,
    raw: [u8; SIZE],
    offset: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Retirement {
    Unknown,
    NoneRecorded,
    Forecast(Date),
    Announced(Option<Date>),
    Retired,
}

impl Retirement {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::NoneRecorded => "none",
            Self::Forecast(_) => "forecast",
            Self::Announced(_) => "announced",
            Self::Retired => "retired",
        }
    }

    pub(super) fn display(self) -> (&'static str, Option<String>) {
        let date = match self {
            Self::Forecast(date) => Some(date),
            Self::Announced(date) => date,
            _ => None,
        };
        (self.key(), date.map(Date::iso))
    }
}

pub(super) fn read(
    input: &mut BufReader<File>,
    block: Option<Block>,
    staff_count: u64,
) -> Result<Option<Forecasts>> {
    let Some(block) = block.filter(|block| block.size >= 4) else {
        return Ok(None);
    };
    let Some(offset) = block.offset.checked_add(4) else {
        return Ok(None);
    };
    input.seek(SeekFrom::Start(block.offset))?;
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    let count = u64::from(u32::from_le_bytes(bytes));
    let Some(size) = count.checked_mul(SIZE as u64).filter(|&size| {
        count <= staff_count && size <= block.size - 4 && offset.checked_add(size).is_some()
    }) else {
        return Ok(None);
    };
    let mut rows = HashMap::new();
    visit_rows::<SIZE>(input, Block { offset, size }, |offset, row| {
        let id = i32_at(row, 0);
        if u64::try_from(id).is_ok_and(|i| i < staff_count) && row[24] != 32 {
            let date = match row[24] {
                1 | 8 => Date::from_calendar_ordinal(row[16..20].try_into().unwrap()),
                _ => None,
            };
            rows.entry(id)
                .and_modify(|d| *d = None)
                .or_insert(date.map(|date| Record {
                    date,
                    raw: *row,
                    offset,
                }));
        }
        Ok(())
    })?;
    Ok(Some(rows))
}

pub(super) fn resolve(
    id: i32,
    ordinal: u64,
    flags: &[u8],
    forecasts: Option<&Forecasts>,
) -> Retirement {
    use Retirement::*;
    if u64::try_from(id) != Ok(ordinal) {
        return Unknown;
    }
    let entry = forecasts
        .and_then(|rows| rows.get(&id))
        .map(|entry| entry.map(|r| r.date));
    match flags.get(id as usize).map(|b| (b >> 4) & 3) {
        Some(2) => Retired,
        Some(1) => Announced(entry.flatten()),
        Some(0) => match entry {
            Some(Some(date)) => Forecast(date),
            None if forecasts.is_some() => NoneRecorded,
            _ => Unknown,
        },
        _ => Unknown,
    }
}

impl Record {
    fn announcement(self) -> Option<Date> {
        Date::from_calendar_ordinal(self.raw[8..12].try_into().unwrap())
            .filter(|&date| date <= self.date)
    }

    fn rescheduled(self, date: Date, today: Date) -> Result<[u8; SIZE]> {
        let prior = self.announcement().ok_or_else(unavailable)?;
        let lead = self.date.days_since(prior).min(date.days_since(today));
        let mut announcement = date;
        for _ in 0..lead {
            announcement = announcement.previous_day().ok_or_else(invalid_date)?;
        }
        let mut after = self.raw;
        after[8..12].copy_from_slice(&announcement.encode()[..4]);
        after[16..20].copy_from_slice(&date.encode()[..4]);
        after[25] = 0;
        Ok(after)
    }
}

fn unavailable() -> crate::Error {
    invalid("Não foi possível confirmar o registro de aposentadoria deste jogador.")
}

fn invalid_date() -> crate::Error {
    invalid("Escolha uma data de aposentadoria posterior à data da carreira.")
}

impl Session {
    pub(super) fn effective_retirement(&self, player: &Player) -> Retirement {
        match self.retirement_edits.get(&player.id) {
            Some(Some(date)) => Retirement::Forecast(*date),
            Some(None) => Retirement::NoneRecorded,
            None => player.retirement,
        }
    }

    pub fn original_retirement(&self, player: &Player) -> (&'static str, Option<String>) {
        player.retirement.display()
    }

    fn retirement_record(&self, player: &Player) -> Option<Record> {
        self.current_date?;
        self.general_links?;
        let record = (*self.forecasts.as_ref()?.get(&player.staff_id)?)?;
        let announced = match player.retirement {
            Retirement::Forecast(_) => false,
            Retirement::Announced(Some(_)) => true,
            _ => return None,
        };
        (player.editable
            && record.announcement().is_some()
            && record.raw[25] == u8::from(announced)
            && (record.raw[24] == 1 || record.raw[8..12] == record.raw[16..20]))
            .then_some(record)
    }

    pub fn can_edit_retirement(&self, player: &Player) -> bool {
        self.retirement_record(player).is_some()
    }

    pub fn stage_retirement(&mut self, id: i32, action: &str) -> Result<()> {
        let player = self.player(id)?;
        let record = self.retirement_record(player).ok_or_else(unavailable)?;
        let date = match action {
            "restore" => {
                self.retirement_edits.remove(&id);
                return Ok(());
            }
            "cancel" => None,
            "1" | "2" | "3" => {
                let years = action.parse().map_err(|_| invalid_date())?;
                Some(record.date.add_years(years).ok_or_else(invalid_date)?)
            }
            iso => Some(Date::parse(iso).map_err(|_| invalid_date())?),
        };
        if date.is_some_and(|d| Some(d) <= self.current_date) {
            return Err(invalid_date());
        }
        if date == Some(record.date) && matches!(player.retirement, Retirement::Forecast(_)) {
            self.retirement_edits.remove(&id);
        } else {
            self.retirement_edits.insert(id, date);
        }
        Ok(())
    }

    pub fn stage_player_profile_with_options(
        &mut self,
        id: i32,
        profile: super::ProfileEdit<'_>,
        scheduled: Option<super::ScheduledTransferRequest<'_>>,
        retirement: Option<&str>,
        concerns: Option<&[u8]>,
    ) -> Result<()> {
        let removal = concerns
            .map(|bits| self.validate_concerns(id, bits))
            .transpose()?;
        let previous = self.retirement_edits.get(&id).copied();
        if let Some(action) = retirement {
            self.stage_retirement(id, action)
                .map_err(|e| e.at("retirement-action"))?;
        }
        let result = self.stage_profile_with_schedule(id, profile, scheduled);
        if result.is_err() && retirement.is_some() {
            if let Some(value) = previous {
                self.retirement_edits.insert(id, value);
            } else {
                self.retirement_edits.remove(&id);
            }
        }
        result?;
        if let Some(mask) = removal {
            self.set_concerns(id, mask);
        }
        Ok(())
    }

    pub fn stage_squad_retirement(&mut self, club: i32, years: u8) -> Result<()> {
        if !(1..=3).contains(&years) || self.club(club).is_none() {
            return Err(unavailable());
        }
        let mut batch = Vec::new();
        for player in &self.players {
            if self.player_directory_club(player) != Some(club)
                || self.retirement_edits.contains_key(&player.id)
                || !matches!(
                    player.retirement,
                    Retirement::Forecast(_) | Retirement::Announced(_)
                )
            {
                continue;
            }
            let date = self
                .retirement_record(player)
                .ok_or_else(unavailable)?
                .date
                .add_years(years)
                .filter(|d| Some(*d) > self.current_date)
                .ok_or_else(invalid_date)?;
            batch.push((player.id, Some(date)));
        }
        if batch.is_empty() {
            return Err(invalid(
                "Não há aposentadorias sem edição para adiar neste elenco.",
            ));
        }
        self.retirement_edits.extend(batch);
        Ok(())
    }

    pub(super) fn verify_retirements(&self, output: &File, index: &Index) -> Result<()> {
        if self.retirement_edits.is_empty() {
            return Ok(());
        }
        let mut reader = BufReader::new(output.try_clone()?);
        let forecasts = read(
            &mut reader,
            Some(index.block("retire.dat")?),
            self.retirement_flags.len() as u64,
        )?
        .ok_or_else(unavailable)?;
        for (&id, &date) in &self.retirement_edits {
            let player = self.player(id)?;
            match (date, forecasts.get(&player.staff_id)) {
                (None, None) => {}
                (Some(expected), Some(Some(record))) => {
                    let original = self.retirement_record(player).ok_or_else(unavailable)?;
                    let today = self.current_date.ok_or_else(unavailable)?;
                    if record.raw != original.rescheduled(expected, today)? {
                        return Err(unavailable());
                    }
                }
                _ => return Err(unavailable()),
            }
        }
        Ok(())
    }

    pub(super) fn export_retirements(
        &mut self,
        output: &mut File,
        patches: &mut Vec<Patch>,
    ) -> Result<()> {
        if self.retirement_edits.is_empty() {
            return Ok(());
        }
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let block = index.block("retire.dat")?;
        let links = self.general_links.ok_or_else(unavailable)?;
        if index
            .block("general.dat")?
            .offset
            .checked_add(super::LINK_START)
            != Some(links)
            || read(
                &mut self.source,
                Some(block),
                self.retirement_flags.len() as u64,
            )? != self.forecasts
        {
            return Err(unavailable());
        }
        let mut removed = Vec::new();
        for (&id, &date) in &self.retirement_edits {
            let player = self.player(id)?;
            let record = self.retirement_record(player).ok_or_else(unavailable)?;
            let staff = player.staff_id as usize;
            let flag = self.retirement_flags[staff];
            let at = links
                .checked_add(
                    (staff as u64)
                        .checked_mul(LINK_SIZE as u64)
                        .ok_or_else(unavailable)?,
                )
                .and_then(|p| p.checked_add(11))
                .ok_or_else(unavailable)?;
            patches.push(Patch::bytes(at, [flag], [flag & !0x30]));
            if let Some(date) = date {
                let after = record.rescheduled(date, self.current_date.ok_or_else(unavailable)?)?;
                patches.push(Patch::bytes(record.offset, record.raw, after));
            } else {
                removed.push(record);
            }
        }
        if removed.is_empty() {
            return Ok(());
        }
        removed.sort_by_key(|r| r.offset);
        let mut count = [0; 4];
        output.seek(SeekFrom::Start(block.offset))?;
        output.read_exact(&mut count)?;
        let count = u32::from_le_bytes(count);
        let prefix = u64::from(count)
            .checked_mul(SIZE as u64)
            .and_then(|s| s.checked_add(4))
            .filter(|&s| s <= block.size)
            .ok_or_else(unavailable)?;
        let end = block
            .offset
            .checked_add(block.size)
            .ok_or_else(unavailable)?;
        let n = u32::try_from(removed.len()).map_err(|_| unavailable())?;
        patches.push(Patch::number(
            block.offset,
            count,
            count.checked_sub(n).ok_or_else(unavailable)?,
        ));
        let size = block.size as u32;
        patches.push(Patch::number(
            index.entry_offset("retire.dat") + 4,
            size,
            size.checked_sub(n.checked_mul(SIZE as u32).ok_or_else(unavailable)?)
                .ok_or_else(unavailable)?,
        ));
        for patch in patches
            .iter_mut()
            .filter(|p| p.offset >= block.offset + 4 && p.offset < end)
        {
            let prior = removed.partition_point(|r| r.offset < patch.offset) as u64;
            let shift = prior.checked_mul(SIZE as u64).ok_or_else(unavailable)?;
            patch.offset = patch.offset.checked_sub(shift).ok_or_else(unavailable)?;
        }
        let mut buffer = [0; 16384];
        let mut check = [0; 16384];
        for (i, record) in removed.iter().enumerate() {
            let start = record
                .offset
                .checked_add(SIZE as u64)
                .filter(|&p| p <= block.offset + prefix)
                .ok_or_else(unavailable)?;
            let stop = removed.get(i + 1).map_or(end, |r| r.offset);
            if record.offset < block.offset + 4 || start > stop {
                return Err(unavailable());
            }
            self.source.seek(SeekFrom::Start(record.offset))?;
            let mut raw = [0; SIZE];
            self.source.read_exact(&mut raw)?;
            if raw != record.raw {
                return Err(unavailable());
            }
            let shift = (i as u64 + 1)
                .checked_mul(SIZE as u64)
                .ok_or_else(unavailable)?;
            let mut pos = start;
            while pos < stop {
                let len = (stop - pos).min(buffer.len() as u64) as usize;
                self.source.read_exact(&mut buffer[..len])?;
                let target = pos
                    .checked_sub(shift)
                    .filter(|&p| p >= block.offset + 4)
                    .ok_or_else(unavailable)?;
                output.seek(SeekFrom::Start(target))?;
                output.write_all(&buffer[..len])?;
                output.seek(SeekFrom::Start(target))?;
                output.read_exact(&mut check[..len])?;
                if check[..len] != buffer[..len] {
                    return Err(unavailable());
                }
                pos += len as u64;
            }
        }
        Ok(())
    }
}
