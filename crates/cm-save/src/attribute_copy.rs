use super::{FIELDS, GOALKEEPER, Player, Result, Session, invalid};
use std::collections::BTreeMap;

pub struct AttributeCopyDraft {
    pub fields: BTreeMap<String, Option<i32>>,
    pub groups: Vec<String>,
    pub copy_ca: bool,
    pub copy_pa: bool,
    pub excluded: Vec<String>,
}

pub struct AttributeCopyRow {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub before: Option<i32>,
    pub source: i32,
    pub after: Option<i32>,
}

impl Session {
    pub fn preview_attribute_copy(
        &self,
        destination: i32,
        source: i32,
        draft: &AttributeCopyDraft,
    ) -> Result<Vec<AttributeCopyRow>> {
        if destination == source {
            return Err(invalid("Escolha outro jogador como origem."));
        }
        let destination = self.player(destination)?;
        let source = self.player(source)?;
        if !destination.editable {
            return Err(invalid(
                "A ficha de destino está disponível apenas para consulta.",
            ));
        }
        let current = self.pending(destination).unwrap_or(destination.abilities);
        let source_ability = self.pending(source).unwrap_or(source.abilities);
        let original_ca = destination.abilities.ca;
        let before = |key: &str, value| draft.fields.get(key).copied().unwrap_or(Some(value));
        let excluded = |key: &str| draft.excluded.iter().any(|field| field == key);
        let chosen = |group: &str| draft.groups.iter().any(|name| name == group);
        let valid_ability = |value| (1..=200).contains(&value);
        let effective_ca = if draft.copy_ca && !excluded("ca") && valid_ability(source_ability.ca) {
            source_ability.ca
        } else {
            before("ca", i32::from(current.ca))
                .and_then(|value| i16::try_from(value).ok())
                .filter(|&value| value == original_ca || valid_ability(value))
                .ok_or_else(|| {
                    invalid("Informe uma CA válida na ficha ou selecione CA para copiar.")
                })?
        };
        let raw = |player: &Player, index: usize| {
            self.attribute_edits
                .get(&player.id)
                .and_then(|edits| edits.get(&index))
                .copied()
                .unwrap_or_else(|| FIELDS[index].raw(&player.attributes))
        };
        let goalkeeper = FIELDS[GOALKEEPER];
        let current_keeper = raw(destination, GOALKEEPER);
        let source_keeper = raw(source, GOALKEEPER);
        let keeper = if chosen(goalkeeper.group)
            && !excluded(goalkeeper.key)
            && (0..=20).contains(&source_keeper)
        {
            source_keeper
        } else {
            before(goalkeeper.key, current_keeper).ok_or_else(|| {
                invalid(
                    "Informe a aptidão como goleiro na ficha ou inclua Posições e pés na cópia.",
                )
            })?
        };
        let mut rows = Vec::new();
        for (enabled, key, label, value, current) in [
            (
                draft.copy_ca,
                "ca",
                "Habilidade atual (CA)",
                source_ability.ca,
                current.ca,
            ),
            (
                draft.copy_pa,
                "pa",
                "Potencial (PA)",
                source_ability.pa,
                current.pa,
            ),
        ] {
            if enabled
                && (before(key, i32::from(current)) != Some(i32::from(value)) || excluded(key))
            {
                rows.push(AttributeCopyRow {
                    key,
                    label,
                    group: "CA e PA",
                    before: before(key, i32::from(current)),
                    source: value.into(),
                    after: valid_ability(value).then_some(value.into()),
                });
            }
        }
        for (index, &field) in FIELDS.iter().enumerate() {
            if !chosen(field.group) {
                continue;
            }
            let original = field.raw(&destination.attributes);
            let desired = field.display(raw(source, index), source_ability.ca, source_keeper);
            let current_raw = raw(destination, index);
            let before = before(
                field.key,
                field.display(current_raw, current.ca, current_keeper),
            );
            let after = field.copy_value(desired, original, effective_ca, keeper);
            // Keep equal-looking values if the selected CA or position would otherwise change them.
            if after != before
                || after != Some(field.display(current_raw, effective_ca, keeper))
                || excluded(field.key)
            {
                rows.push(AttributeCopyRow {
                    key: field.key,
                    label: field.label,
                    group: field.group,
                    before,
                    source: desired,
                    after,
                });
            }
        }
        Ok(rows)
    }
}
