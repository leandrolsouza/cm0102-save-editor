use super::{LINK_SIZE, Patch, Player, Result, Session, invalid};

// Bits 0..31 em contract +64, 32..63 em +69. O bit 63 compartilha
// a chave de referência do rival e não tem texto confirmado.
const KNOWN: u64 = 0x7fff_ffff_8000_1fff;
fn reference(bit: u8) -> Option<u32> {
    match bit {
        31 | 61 | 62 => Some(1u32 << (bit % 32)),
        _ => None,
    }
}

impl Session {
    fn concern_mask(&self, p: &Player) -> u64 {
        if !p.editable || self.concern_links.get(p.staff_id as usize).is_none() {
            return 0;
        }
        p.contracts.current.map_or(0, |c| c.concerns & KNOWN)
    }

    pub fn concerns(&self, p: &Player) -> Vec<(u8, Option<String>, bool)> {
        let mask = self.concern_mask(p);
        let removed = self.concern_edits.get(&p.id).copied().unwrap_or_default();
        (0..64)
            .filter(|&bit| mask & (1u64 << bit) != 0)
            .map(|bit| {
                let name = reference(bit).and_then(|key| {
                    let &(id, _) = self.concern_links[p.staff_id as usize]
                        .iter()
                        .find(|(_, k)| *k == key)?;
                    self.person(id).map(|person| person.name.clone())
                });
                (bit, name, removed & (1u64 << bit) != 0)
            })
            .collect()
    }

    pub fn teammates(&self, p: &Player) -> Vec<(i32, String)> {
        let Some(club) = self.player_directory_club(p) else {
            return Vec::new();
        };
        self.players
            .iter()
            .filter(|q| q.id != p.id && self.player_directory_club(q) == Some(club))
            .map(|q| (q.staff_id, q.name.clone()))
            .collect()
    }

    pub(super) fn validate_concerns(&self, id: i32, bits: &[u8]) -> Result<u64> {
        let available = self.concern_mask(self.player(id)?);
        let mut mask = 0;
        for &bit in bits {
            if bit >= 64 || available & (1u64 << bit) == 0 {
                return Err(invalid(
                    "Motivo de insatisfação indisponível neste contrato.",
                ));
            }
            mask |= 1u64 << bit;
        }
        Ok(mask)
    }

    pub(super) fn set_concerns(&mut self, id: i32, mask: u64) {
        if mask == 0 {
            self.concern_edits.remove(&id);
        } else {
            self.concern_edits.insert(id, mask);
        }
    }

    pub fn clear_squad_concerns(&mut self, club: i32) -> Result<()> {
        let batch: Vec<_> = self
            .players
            .iter()
            .filter(|p| self.player_directory_club(p) == Some(club))
            .map(|p| (p.id, self.concern_mask(p)))
            .filter(|(id, mask)| *mask != 0 && self.concern_edits.get(id) != Some(mask))
            .collect();
        if batch.is_empty() {
            return Err(invalid(
                "Não há novos motivos de insatisfação para remover neste elenco.",
            ));
        }
        self.concern_edits.extend(batch);
        Ok(())
    }

    pub(super) fn export_concerns(&self, edits: &mut Vec<Patch>) -> Result<()> {
        for (&id, &mask) in &self.concern_edits {
            let p = self.player(id)?;
            let c = p
                .contracts
                .current
                .ok_or_else(|| invalid("Motivo de insatisfação indisponível neste contrato."))?;
            for (offset, shift) in [(64, 0), (69, 32)] {
                let before = (c.concerns >> shift) as u32;
                let after = before & !((mask >> shift) as u32);
                if before != after {
                    edits.push(Patch::bytes(
                        c.offset + offset,
                        before.to_le_bytes(),
                        after.to_le_bytes(),
                    ));
                }
            }
            // CM 00549D60 apaga somente a pessoa e a chave, sem deslocar a segunda referência.
            let staff = p.staff_id as usize;
            for bit in [31, 61, 62] {
                if mask & (1u64 << bit) == 0 || (bit == 31 && c.concerns >> 63 != 0) {
                    continue;
                }
                let links = &self.concern_links[staff];
                if let Some(slot) = links
                    .iter()
                    .position(|&(_, key)| Some(key) == reference(bit))
                {
                    let (person, key) = links[slot];
                    let at =
                        self.general_links.unwrap() + (staff * LINK_SIZE + 39 + 20 * slot) as u64;
                    edits.push(Patch::bytes(at, person.to_le_bytes(), [255; 4]));
                    edits.push(Patch::bytes(at + 16, key.to_le_bytes(), [255; 4]));
                }
            }
        }
        Ok(())
    }
}
