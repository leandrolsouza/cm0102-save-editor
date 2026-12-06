use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const PREFS_SIZE: usize = 535;
const PREFS_MAGIC: [u8; 4] = 0x1553_117c_u32.to_le_bytes();
const CURRENCY_OFFSET: usize = 12;

pub struct GameCurrency {
    pub index: u8,
    pub multiplier: f64,
}

pub fn game_currency(save: Option<&Path>, installation: Option<&Path>) -> Option<GameCurrency> {
    if let Some(folder) = installation {
        return read_preference(folder);
    }
    save?.parent()?.ancestors().find_map(read_preference)
}

fn read_preference(folder: &Path) -> Option<GameCurrency> {
    let mut config = File::open(folder.join("game.cfg")).ok()?;
    let mut header = [0; CURRENCY_OFFSET + 1];
    config.read_exact(&mut header).ok()?;
    let index = currency_index(&header, config.metadata().ok()?.len())?;
    let multiplier = File::open(folder.join("cm0102.exe"))
        .ok()
        .and_then(patch_multiplier)
        .unwrap_or(1.0);
    Some(GameCurrency { index, multiplier })
}

fn currency_index(header: &[u8], size: u64) -> Option<u8> {
    let index = *header.get(CURRENCY_OFFSET)?;
    (size == PREFS_SIZE as u64 && header.starts_with(&PREFS_MAGIC) && index < 26).then_some(index)
}

fn patch_multiplier(mut exe: impl Read + Seek) -> Option<f64> {
    let mut entry = [0; 6];
    exe.seek(SeekFrom::Start(0x3f7f0)).ok()?;
    exe.read_exact(&mut entry).ok()?;
    if entry != [0xe9, 0x0b, 0x72, 0x52, 0, 0x90] {
        return None;
    }
    // The supported patch calls the original selector and scales its chosen rate.
    let mut hook = [0; 22];
    exe.seek(SeekFrom::Start(0x566a14)).ok()?;
    exe.read_exact(&mut hook).ok()?;
    if hook
        != [
            0xdd, 5, 0xc1, 0x96, 0x91, 0, 0xdc, 0x0d, 0xb8, 0x9c, 0xad, 0, 0xdd, 0x1d, 0xb8, 0x9c,
            0xad, 0, 0x83, 0xc4, 4, 0xc3,
        ]
    {
        return None;
    }
    let mut bytes = [0; 8];
    exe.seek(SeekFrom::Start(0x5196c1)).ok()?;
    exe.read_exact(&mut bytes).ok()?;
    let rate = f64::from_le_bytes(bytes);
    (rate.is_finite() && (0.01..=100.0).contains(&rate)).then_some(rate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn recognizes_only_the_supported_patch_with_a_valid_multiplier() {
        let mut image = vec![0; 0x566a14 + 22];
        image[0x3f7f0..0x3f7f6].copy_from_slice(&[0xe9, 0x0b, 0x72, 0x52, 0, 0x90]);
        image[0x566a14..].copy_from_slice(&[
            0xdd, 5, 0xc1, 0x96, 0x91, 0, 0xdc, 0x0d, 0xb8, 0x9c, 0xad, 0, 0xdd, 0x1d, 0xb8, 0x9c,
            0xad, 0, 0x83, 0xc4, 4, 0xc3,
        ]);
        for (rate, expected) in [(2.5_f64, Some(2.5)), (0.0, None), (f64::NAN, None)] {
            image[0x5196c1..0x5196c9].copy_from_slice(&rate.to_le_bytes());
            assert_eq!(patch_multiplier(Cursor::new(&image)), expected);
        }
        image[0x5196c1..0x5196c9].copy_from_slice(&2.5_f64.to_le_bytes());
        assert_eq!(
            patch_multiplier(Cursor::new(&image[..image.len() - 1])),
            None
        );
        image[0x566a14] = 0;
        assert_eq!(patch_multiplier(Cursor::new(&image)), None);
    }

    #[test]
    fn reads_only_the_currency_byte_of_recognized_preferences() {
        let mut header = [0; CURRENCY_OFFSET + 1];
        header[..4].copy_from_slice(&PREFS_MAGIC);
        header[8] = 9;
        header[CURRENCY_OFFSET] = 4;
        assert_eq!(currency_index(&header, 535), Some(4));
        assert_eq!(currency_index(&header, 534), None);
        assert_eq!(currency_index(&header[..12], 535), None);
        header[CURRENCY_OFFSET] = 26;
        assert_eq!(currency_index(&header, 535), None);
        header[CURRENCY_OFFSET] = 0;
        header[0] = 0;
        assert_eq!(currency_index(&header, 535), None);
    }
}
