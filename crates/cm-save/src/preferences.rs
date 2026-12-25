pub(crate) const RECORD_SIZE: usize = 52;
pub(crate) const STAFF_REFERENCE: usize = 101;
pub(crate) const CLUB_MANAGER: usize = 207;
pub(crate) const EMPTY: i32 = -1;

pub type PreferenceIds = [[Option<i32>; 3]; 4];
pub(crate) type RawPreferences = [[i32; 3]; 4];

#[derive(Debug, PartialEq, Eq)]
pub struct PreferenceTarget {
    pub id: i32,
    pub name: Option<String>,
    pub club: Option<String>,
}

pub struct Preferences {
    pub creating: bool,
    pub in_batch: bool,
    pub original: [[Option<PreferenceTarget>; 3]; 4],
    pub pending: Option<[[Option<PreferenceTarget>; 3]; 4]>,
    pub editable: bool,
    pub current_club: Option<PreferenceTarget>,
    pub manager: Option<PreferenceTarget>,
}

pub(crate) struct Person {
    pub id: i32,
    pub name: String,
    pub search: String,
    pub club: Option<i32>,
    pub job: u8,
    pub unattached: bool,
    pub record_player: Option<i32>,
    pub preference_link: Option<(i32, i32)>,
}

pub(crate) struct PreferenceRecord {
    pub offset: u64,
    pub lists: RawPreferences,
    pub owners: usize,
}

impl PreferenceRecord {
    pub fn from_row(offset: u64, row: &[u8; RECORD_SIZE]) -> Self {
        let lists = std::array::from_fn(|list| {
            std::array::from_fn(|slot| crate::i32_at(row, field_offset(list, slot)))
        });
        Self {
            offset,
            lists,
            owners: 0,
        }
    }
}

pub(crate) const fn is_club_list(list: usize) -> bool {
    list < 2
}

pub(crate) const fn field_offset(list: usize, slot: usize) -> usize {
    4 + 12 * list + 4 * slot
}
