use crate::{Error, Result, invalid, latin1, open_source, u32_at};
use std::{
    collections::{BTreeMap, btree_map::Entry},
    io::{BufReader, Read},
    path::Path,
};

const HEADER_SIZE: usize = 12;
const ENTRY_SIZE: usize = 268;

#[derive(Debug, Clone, Copy)]
pub struct Block {
    pub offset: u64,
    pub size: u64,
}

#[derive(Debug)]
pub struct Index {
    pub length: u64,
    blocks: BTreeMap<String, (Block, u64)>,
}

impl Index {
    pub fn open(path: &Path) -> Result<Self> {
        let file = open_source(path)?;
        let length = file.metadata()?.len();
        Self::read(BufReader::new(file), length)
    }

    pub fn read(mut input: impl Read, length: u64) -> Result<Self> {
        let mut header = [0; HEADER_SIZE];
        input.read_exact(&mut header)?;
        match u32_at(&header, 0) {
            3 => {}
            4 => return Err(Error::Compressed),
            _ => {
                return Err(invalid(
                    "Formato de save incompatível. Escolha um .sav do CM 01/02.",
                ));
            }
        }
        let count = u64::from(u32_at(&header, 8));
        let index_end = HEADER_SIZE as u64 + count * ENTRY_SIZE as u64;
        if count == 0 || index_end > length {
            return Err(invalid("Índice do save incompleto ou inválido."));
        }
        let mut blocks = BTreeMap::new();
        let mut occupied = Vec::new();
        for ordinal in 0..count {
            let mut entry = [0; ENTRY_SIZE];
            input.read_exact(&mut entry)?;
            let offset = u64::from(u32_at(&entry, 0));
            let size = u64::from(u32_at(&entry, 4));
            let name = latin1(&entry[8..]);
            // Offsets and sizes are 32-bit on disk and widened before adding.
            if name.is_empty() || offset + size > length || (size != 0 && offset < index_end) {
                return Err(invalid(format!(
                    "Entrada inválida no índice do save ({name})."
                )));
            }
            if size != 0 {
                occupied.push((offset, offset + size));
            }
            match blocks.entry(name) {
                Entry::Vacant(entry) => {
                    let entry_offset = HEADER_SIZE as u64 + ordinal * ENTRY_SIZE as u64;
                    entry.insert((Block { offset, size }, entry_offset));
                }
                Entry::Occupied(entry) => {
                    return Err(invalid(format!(
                        "Bloco duplicado no save ({}).",
                        entry.key()
                    )));
                }
            }
        }
        occupied.sort_unstable();
        if occupied.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(invalid("O índice aponta para blocos sobrepostos."));
        }
        Ok(Self { length, blocks })
    }

    pub fn blocks(&self) -> impl ExactSizeIterator<Item = (&str, &Block)> {
        self.blocks
            .iter()
            .map(|(name, (block, _))| (name.as_str(), block))
    }

    pub fn block(&self, name: &str) -> Result<Block> {
        self.blocks
            .get(name)
            .map(|&(block, _)| block)
            .ok_or_else(|| invalid(format!("Falta o bloco {name}. Este save é incompatível.")))
    }

    pub(crate) fn entry_offset(&self, name: &str) -> u64 {
        self.blocks[name].1
    }
}
