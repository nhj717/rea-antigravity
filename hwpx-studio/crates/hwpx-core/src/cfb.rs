//! Clean-room pure-Rust MS-CFB (OLE2 Compound File Binary Format) reader.
//! Implemented directly from Microsoft's public `[MS-CFB]` specification.

use std::collections::{HashMap, HashSet};

use crate::error::{HwpxError, Result};

pub const CFB_SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const MAXREGSECT: u32 = 0xFFFF_FFFA;
const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
const FREESECT: u32 = 0xFFFF_FFFF;
const NOSTREAM: u32 = 0xFFFF_FFFF;

#[derive(Debug, Clone)]
pub struct CfbEntry {
    pub path: String,
    pub is_stream: bool,
    pub start_sector: u32,
    pub size: usize,
}

#[derive(Debug, Clone)]
struct RawDirEntry {
    name: String,
    obj_type: u8,
    left: u32,
    right: u32,
    child: u32,
    start_sector: u32,
    size: usize,
}

/// Read-only view over an MS-CFB (OLE2) binary container.
pub struct CfbArchive<'a> {
    data: &'a [u8],
    sector_size: usize,
    mini_sector_size: usize,
    mini_cutoff: usize,
    fat: Vec<u32>,
    mini_fat: Vec<u32>,
    mini_stream: Vec<u8>,
    entries: Vec<CfbEntry>,
    by_path: HashMap<String, usize>,
}

fn read_u16_le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn read_u32_le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}

fn read_u64_le(b: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        b[off],
        b[off + 1],
        b[off + 2],
        b[off + 3],
        b[off + 4],
        b[off + 5],
        b[off + 6],
        b[off + 7],
    ])
}

impl<'a> CfbArchive<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self> {
        if data.len() < 512 || data[..8] != CFB_SIGNATURE {
            return Err(HwpxError::InvalidPackage(
                "Invalid MS-CFB (OLE2) header signature".to_string(),
            ));
        }

        let major_ver = read_u16_le(data, 0x1A);
        let sector_shift = read_u16_le(data, 0x1E);
        let mini_sector_shift = read_u16_le(data, 0x20);
        if sector_shift < 7 || sector_shift > 16 || mini_sector_shift < 4 || mini_sector_shift > sector_shift {
            return Err(HwpxError::InvalidPackage(format!(
                "Unsupported CFB sector shifts: {sector_shift}/{mini_sector_shift}"
            )));
        }

        let sector_size = 1usize << sector_shift;
        let mini_sector_size = 1usize << mini_sector_shift;
        let first_dir_sector = read_u32_le(data, 0x30);
        let mini_cutoff = read_u32_le(data, 0x38) as usize;
        let first_minifat_sector = read_u32_le(data, 0x3C);
        let first_difat_sector = read_u32_le(data, 0x44);
        let difat_count = read_u32_le(data, 0x48) as usize;

        // 1. Collect FAT sector IDs from header DIFAT (109 entries) + chained DIFAT sectors
        let mut fat_sectors: Vec<u32> = Vec::new();
        for i in 0..109 {
            let sid = read_u32_le(data, 0x4C + i * 4);
            if sid <= MAXREGSECT {
                fat_sectors.push(sid);
            }
        }

        let mut difat_sid = first_difat_sector;
        let mut difat_seen = HashSet::new();
        let entries_per_difat = (sector_size / 4).saturating_sub(1);
        for _ in 0..difat_count.min(4096) {
            if difat_sid > MAXREGSECT || !difat_seen.insert(difat_sid) {
                break;
            }
            let Some(sec) = Self::slice_sector(data, sector_size, difat_sid) else {
                break;
            };
            for j in 0..entries_per_difat {
                let sid = read_u32_le(sec, j * 4);
                if sid <= MAXREGSECT {
                    fat_sectors.push(sid);
                }
            }
            difat_sid = read_u32_le(sec, entries_per_difat * 4);
        }

        // 2. Build FAT table
        let mut fat: Vec<u32> = Vec::with_capacity(fat_sectors.len() * (sector_size / 4));
        for &fsid in &fat_sectors {
            if let Some(sec) = Self::slice_sector(data, sector_size, fsid) {
                for off in (0..sector_size).step_by(4) {
                    fat.push(read_u32_le(sec, off));
                }
            }
        }

        // 3. Read directory stream and decode 128-byte entries
        let dir_bytes = Self::read_fat_chain(data, sector_size, &fat, first_dir_sector, None);
        let mut raw_dirs: Vec<RawDirEntry> = Vec::new();
        for chunk in dir_bytes.chunks_exact(128) {
            let obj_type = chunk[66];
            let name_len = (read_u16_le(chunk, 64) as usize).min(64);
            let mut u16s = Vec::with_capacity(name_len / 2);
            for off in (0..name_len.saturating_sub(2)).step_by(2) {
                let code = read_u16_le(chunk, off);
                if code == 0 {
                    break;
                }
                u16s.push(code);
            }
            let name = String::from_utf16_lossy(&u16s);
            let left = read_u32_le(chunk, 68);
            let right = read_u32_le(chunk, 72);
            let child = read_u32_le(chunk, 76);
            let start_sector = read_u32_le(chunk, 116);
            let size = if major_ver >= 4 {
                read_u64_le(chunk, 120) as usize
            } else {
                read_u32_le(chunk, 120) as usize
            };
            raw_dirs.push(RawDirEntry {
                name,
                obj_type,
                left,
                right,
                child,
                start_sector,
                size,
            });
        }

        if raw_dirs.is_empty() {
            return Err(HwpxError::InvalidPackage(
                "CFB archive has empty directory stream".to_string(),
            ));
        }

        // 4. Read MiniFAT and Root MiniStream
        let minifat_bytes = if first_minifat_sector <= MAXREGSECT {
            Self::read_fat_chain(data, sector_size, &fat, first_minifat_sector, None)
        } else {
            Vec::new()
        };
        let mut mini_fat = Vec::with_capacity(minifat_bytes.len() / 4);
        for off in (0..minifat_bytes.len() - (minifat_bytes.len() % 4)).step_by(4) {
            mini_fat.push(read_u32_le(&minifat_bytes, off));
        }

        let root = &raw_dirs[0];
        let mini_stream = if root.start_sector <= MAXREGSECT && root.size > 0 {
            Self::read_fat_chain(data, sector_size, &fat, root.start_sector, Some(root.size))
        } else {
            Vec::new()
        };

        // 5. Walk directory tree from Root Entry's child
        let mut entries = Vec::new();
        let mut by_path = HashMap::new();
        let mut visited = HashSet::new();
        if root.child != NOSTREAM {
            Self::walk_dir_tree(
                &raw_dirs,
                root.child,
                "",
                &mut visited,
                &mut entries,
                &mut by_path,
            );
        }

        Ok(Self {
            data,
            sector_size,
            mini_sector_size,
            mini_cutoff,
            fat,
            mini_fat,
            mini_stream,
            entries,
            by_path,
        })
    }

    fn slice_sector(data: &'a [u8], sector_size: usize, sid: u32) -> Option<&'a [u8]> {
        let start = (sid as usize).checked_add(1)?.checked_mul(sector_size)?;
        let end = start.checked_add(sector_size)?;
        if end <= data.len() {
            Some(&data[start..end])
        } else if start < data.len() {
            Some(&data[start..])
        } else {
            None
        }
    }

    fn read_fat_chain(
        data: &'a [u8],
        sector_size: usize,
        fat: &[u32],
        start_sid: u32,
        limit: Option<usize>,
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(limit.unwrap_or(sector_size * 4));
        let mut cur = start_sid;
        let max_steps = fat.len().max(1) + 2;
        let mut seen = HashSet::new();

        for _ in 0..max_steps {
            if cur > MAXREGSECT || cur == ENDOFCHAIN || cur == FREESECT || !seen.insert(cur) {
                break;
            }
            let Some(sec) = Self::slice_sector(data, sector_size, cur) else {
                break;
            };
            out.extend_from_slice(sec);
            if let Some(max_len) = limit {
                if out.len() >= max_len {
                    out.truncate(max_len);
                    break;
                }
            }
            cur = fat.get(cur as usize).copied().unwrap_or(ENDOFCHAIN);
        }

        if let Some(max_len) = limit {
            if out.len() > max_len {
                out.truncate(max_len);
            }
        }
        out
    }

    fn walk_dir_tree(
        raw: &[RawDirEntry],
        did: u32,
        prefix: &str,
        visited: &mut HashSet<u32>,
        entries: &mut Vec<CfbEntry>,
        by_path: &mut HashMap<String, usize>,
    ) {
        if did == NOSTREAM || !visited.insert(did) {
            return;
        }
        let Some(node) = raw.get(did as usize) else {
            return;
        };

        // In-order traversal of red-black sibling tree
        if node.left != NOSTREAM {
            Self::walk_dir_tree(raw, node.left, prefix, visited, entries, by_path);
        }

        if node.obj_type == 1 || node.obj_type == 2 {
            let path = if prefix.is_empty() {
                node.name.clone()
            } else {
                format!("{prefix}/{}", node.name)
            };
            let is_stream = node.obj_type == 2;
            let idx = entries.len();
            entries.push(CfbEntry {
                path: path.clone(),
                is_stream,
                start_sector: node.start_sector,
                size: node.size,
            });
            by_path.insert(path.clone(), idx);

            if node.obj_type == 1 && node.child != NOSTREAM {
                Self::walk_dir_tree(raw, node.child, &path, visited, entries, by_path);
            }
        }

        if node.right != NOSTREAM {
            Self::walk_dir_tree(raw, node.right, prefix, visited, entries, by_path);
        }
    }

    pub fn entries(&self) -> &[CfbEntry] {
        &self.entries
    }

    pub fn read_stream(&self, path: &str) -> Option<Vec<u8>> {
        let &idx = self.by_path.get(path)?;
        let entry = &self.entries[idx];
        if !entry.is_stream {
            return None;
        }
        if entry.size == 0 {
            return Some(Vec::new());
        }

        if entry.size < self.mini_cutoff && !self.mini_stream.is_empty() {
            let mut out = Vec::with_capacity(entry.size);
            let mut cur = entry.start_sector;
            let mut seen = HashSet::new();
            let max_steps = self.mini_fat.len().max(1) + 2;

            for _ in 0..max_steps {
                if cur > MAXREGSECT || cur == ENDOFCHAIN || cur == FREESECT || !seen.insert(cur) {
                    break;
                }
                let start = (cur as usize) * self.mini_sector_size;
                let end = (start + self.mini_sector_size).min(self.mini_stream.len());
                if start >= self.mini_stream.len() {
                    break;
                }
                out.extend_from_slice(&self.mini_stream[start..end]);
                if out.len() >= entry.size {
                    out.truncate(entry.size);
                    break;
                }
                cur = self.mini_fat.get(cur as usize).copied().unwrap_or(ENDOFCHAIN);
            }
            out.truncate(entry.size);
            Some(out)
        } else {
            Some(Self::read_fat_chain(
                self.data,
                self.sector_size,
                &self.fat,
                entry.start_sector,
                Some(entry.size),
            ))
        }
    }
}

/// Minimal CFB v3 writer used in unit tests to synthesize genuine OLE2 `.hwp` 5.0 test files.
#[cfg(test)]
pub fn build_test_cfb(streams: &[(&str, &[u8])]) -> Vec<u8> {
    const SEC: usize = 512;
    const FATSECT: u32 = 0xFFFF_FFFD;

    // Group into top-level streams and 1-level storages (e.g., "BodyText/Section0")
    let mut storages: Vec<String> = Vec::new();
    for (path, _) in streams {
        if let Some((dir, _)) = path.split_once('/') {
            if !storages.iter().any(|s| s == dir) {
                storages.push(dir.to_string());
            }
        }
    }

    // Allocate stream data sectors starting at sector 0; force all streams into regular FAT
    // by setting mini_cutoff = 0!
    let mut sector_bufs: Vec<[u8; SEC]> = Vec::new();
    let mut fat: Vec<u32> = Vec::new();

    let mut alloc_chain = |bytes: &[u8]| -> u32 {
        if bytes.is_empty() {
            return ENDOFCHAIN;
        }
        let first = sector_bufs.len() as u32;
        let chunks: Vec<&[u8]> = bytes.chunks(SEC).collect();
        for (i, ch) in chunks.iter().enumerate() {
            let mut s = [0u8; SEC];
            s[..ch.len()].copy_from_slice(ch);
            let sid = sector_bufs.len() as u32;
            sector_bufs.push(s);
            let next = if i + 1 < chunks.len() { sid + 1 } else { ENDOFCHAIN };
            fat.push(next);
        }
        first
    };

    struct Node {
        name: String,
        obj_type: u8,
        left: u32,
        right: u32,
        child: u32,
        start_sector: u32,
        size: u32,
    }

    let mut nodes: Vec<Node> = vec![Node {
        name: "Root Entry".to_string(),
        obj_type: 5,
        left: NOSTREAM,
        right: NOSTREAM,
        child: NOSTREAM,
        start_sector: ENDOFCHAIN,
        size: 0,
    }];

    // Top-level entries: storages + root-level streams
    let mut root_children: Vec<u32> = Vec::new();
    let mut storage_did: HashMap<String, u32> = HashMap::new();

    for st in &storages {
        let did = nodes.len() as u32;
        nodes.push(Node {
            name: st.clone(),
            obj_type: 1,
            left: NOSTREAM,
            right: NOSTREAM,
            child: NOSTREAM,
            start_sector: 0,
            size: 0,
        });
        storage_did.insert(st.clone(), did);
        root_children.push(did);
    }

    let mut storage_children: HashMap<u32, Vec<u32>> = HashMap::new();
    for (path, payload) in streams {
        let start_sector = alloc_chain(payload);
        if let Some((dir, leaf)) = path.split_once('/') {
            let did = nodes.len() as u32;
            nodes.push(Node {
                name: leaf.to_string(),
                obj_type: 2,
                left: NOSTREAM,
                right: NOSTREAM,
                child: NOSTREAM,
                start_sector,
                size: payload.len() as u32,
            });
            let parent = storage_did[dir];
            storage_children.entry(parent).or_default().push(did);
        } else {
            let did = nodes.len() as u32;
            nodes.push(Node {
                name: (*path).to_string(),
                obj_type: 2,
                left: NOSTREAM,
                right: NOSTREAM,
                child: NOSTREAM,
                start_sector,
                size: payload.len() as u32,
            });
            root_children.push(did);
        }
    }

    // Link children as a simple right-chained binary tree
    let link_siblings = |nodes: &mut [Node], kids: &[u32]| -> u32 {
        if kids.is_empty() {
            return NOSTREAM;
        }
        for i in 0..kids.len() - 1 {
            nodes[kids[i] as usize].right = kids[i + 1];
        }
        kids[0]
    };

    nodes[0].child = link_siblings(&mut nodes, &root_children);
    for (parent, kids) in storage_children {
        nodes[parent as usize].child = link_siblings(&mut nodes, &kids);
    }

    // Serialize directory stream into 128-byte entries
    let mut dir_bytes = Vec::with_capacity(nodes.len() * 128);
    for n in &nodes {
        let mut ent = [0u8; 128];
        let utf16: Vec<u16> = n.name.encode_utf16().chain(std::iter::once(0)).collect();
        for (i, &code) in utf16.iter().take(32).enumerate() {
            ent[i * 2..i * 2 + 2].copy_from_slice(&code.to_le_bytes());
        }
        let name_bytes = (utf16.len().min(32) * 2) as u16;
        ent[64..66].copy_from_slice(&name_bytes.to_le_bytes());
        ent[66] = n.obj_type;
        ent[67] = 1; // black
        ent[68..72].copy_from_slice(&n.left.to_le_bytes());
        ent[72..76].copy_from_slice(&n.right.to_le_bytes());
        ent[76..80].copy_from_slice(&n.child.to_le_bytes());
        ent[116..120].copy_from_slice(&n.start_sector.to_le_bytes());
        ent[120..124].copy_from_slice(&n.size.to_le_bytes());
        dir_bytes.extend_from_slice(&ent);
    }
    let first_dir_sector = alloc_chain(&dir_bytes);

    // Reserve FAT sector(s)
    let fat_sector_id = sector_bufs.len() as u32;
    fat.push(FATSECT);
    let mut fat_sec = [0xFFu8; SEC];
    for (i, &val) in fat.iter().take(SEC / 4).enumerate() {
        fat_sec[i * 4..i * 4 + 4].copy_from_slice(&val.to_le_bytes());
    }
    sector_bufs.push(fat_sec);

    // Build 512-byte CFB v3 header
    let mut hdr = [0u8; SEC];
    hdr[0..8].copy_from_slice(&CFB_SIGNATURE);
    hdr[0x18..0x1A].copy_from_slice(&0x003Eu16.to_le_bytes()); // minor version
    hdr[0x1A..0x1C].copy_from_slice(&0x0003u16.to_le_bytes()); // major v3
    hdr[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes()); // little-endian
    hdr[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());      // 512B sectors
    hdr[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());      // 64B mini sectors
    hdr[0x2C..0x30].copy_from_slice(&1u32.to_le_bytes());      // 1 FAT sector
    hdr[0x30..0x34].copy_from_slice(&first_dir_sector.to_le_bytes());
    hdr[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes());      // mini_cutoff = 0 (all normal FAT)
    hdr[0x3C..0x40].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
    hdr[0x44..0x48].copy_from_slice(&ENDOFCHAIN.to_le_bytes());
    for i in 0..109 {
        let sid = if i == 0 { fat_sector_id } else { FREESECT };
        hdr[0x4C + i * 4..0x50 + i * 4].copy_from_slice(&sid.to_le_bytes());
    }

    let mut out = Vec::with_capacity((1 + sector_bufs.len()) * SEC);
    out.extend_from_slice(&hdr);
    for s in sector_bufs {
        out.extend_from_slice(&s);
    }
    out
}
