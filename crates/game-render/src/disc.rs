//! Getting bytes off the user's own disc, at runtime, in three hops.
//!
//! 1. **ISO 9660.** A PS2 disc is plain ISO 9660 with 2048-byte sectors and no extensions worth reading.
//!    The primary volume descriptor is at sector 16; its root directory record is at +156; every file in
//!    the root is a (extent, size) pair. The only file this crate wants is `MX.PSR`.
//! 2. **`MX.PSR`.** One container holding the whole game, parsed by [`game_sim::archive::Psr`]: a
//!    directory at the front and every member aligned to a disc sector. Members are not compressed here.
//! 3. **`.res`.** Each track, bike and menu is one of those members, and is itself an archive of
//!    deflate-compressed blocks — [`game_sim::archive::Res`]. Reading one 400-byte material out of a
//!    10 MB track inflates the one block it lives in.
//!
//! Nothing is cached to disk and nothing is copied into the repository: the disc stays the only source.
//!
//! A data folder is the same disc with its members as loose files: `Disc::open_folder` reads a folder
//! whose `manifest.json` lists the members in the PSR's own order, and `member()` reads them off the
//! disk instead of out of the image. A `data-patch/<version>/` folder beside it shadows members by
//! name, patch first. The ISO path stays, for dev builds and tests.

use game_sim::archive::{Entry, Psr};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const SECTOR: u64 = 2048;

/// The data pack's manifest, beside the extracted members in a data folder.
const MANIFEST: &str = "manifest.json";

/// Anything a disc image can be read out of by offset: a file on the desktop, or the browser's own
/// storage behind the web shell's host calls (N4), where there is no file system to open a path in.
/// `Send`, so a ride can be loaded on a thread of its own (P127).
pub trait Image: Read + Seek + Send {}
impl<T: Read + Seek + Send> Image for T {}

/// Where a [`Disc`]'s members come from.
enum Source {
    /// An ISO 9660 image, with `MX.PSR` at `psr_at` in it.
    Image { file: Box<dyn Image>, psr_at: u64 },
    /// A folder of extracted members, listed by its manifest.
    Folder { root: PathBuf },
}

/// An opened disc image, with `MX.PSR`'s directory in memory.
pub struct Disc {
    source: Source,
    psr: Psr,
    /// A patch folder shadowing the base members, by normalised name.
    patch: Option<PathBuf>,
}

impl Disc {
    /// Open an ISO 9660 image and find `MX.PSR` in its root directory.
    pub fn open(path: &Path) -> Result<Disc, String> {
        // The page's disc is not a file (the browser has no file system to open one from): its path is
        // only the name [`Disc::configured_path`] gives it, so opening that path again — as the
        // disc's music does for each song — opens the page's copy.
        #[cfg(target_arch = "wasm32")]
        if let Some(open) = PAGE_DISC.get().filter(|_| path == Path::new(PAGE_DISC_PATH)) {
            return Disc::read_from(open()?);
        }
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Disc::read_from(Box::new(file)).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The same, out of an image that is not a file: the browser hands the shell its copy of the disc
    /// a read at a time.
    pub fn read_from(mut file: Box<dyn Image>) -> Result<Disc, String> {
        let pvd = read_at(&mut file, 16 * SECTOR, SECTOR as usize)?;
        if pvd.len() < 6 || &pvd[1..6] != b"CD001" {
            return Err("no CD001 at sector 16".to_string());
        }
        let (root_extent, root_size) = (le32(&pvd[156 + 2..]), le32(&pvd[156 + 10..]) as usize);
        let root = read_at(&mut file, root_extent as u64 * SECTOR, root_size)?;
        let psr_at = find_in_directory(&root, "MX.PSR")
            .ok_or("no MX.PSR in the root directory")?;
        // 64 KiB covers the header and the whole directory; `Psr::parse` says so if it does not.
        let front = read_at(&mut file, psr_at, 64 << 10)?;
        let psr = Psr::parse(&front)?;
        Ok(Disc {
            source: Source::Image { file, psr_at },
            psr,
            patch: None,
        })
    }

    /// A folder of extracted members (`data/`): its `manifest.json` lists the members in the PSR's
    /// own order, each a file under the folder named as [`Entry::path`] spells it. The manifest is
    /// the directory; the folder is never walked, so the order is the disc's, not the filesystem's.
    pub fn open_folder(root: &Path) -> Result<Disc, String> {
        Disc::open_folder_patched(root, None)
    }

    /// The same, with a patch folder shadowing members by name (patch first, base after).
    pub fn open_folder_patched(root: &Path, patch: Option<PathBuf>) -> Result<Disc, String> {
        let entries = read_manifest_entries(&root.join(MANIFEST))?;
        Ok(Disc {
            source: Source::Folder { root: root.to_path_buf() },
            psr: Psr { entries, dir_bytes: 0 },
            patch: patch.filter(|p| p.is_dir()),
        })
    }

    /// The disc this crate's tools use when nothing else is said: `[game] iso` from `kit.toml`, looked
    /// for in this directory and its parents — or `[game] data_dir`, a folder of extracted members,
    /// which wins over the image when both are named. The error is the message a test should skip with.
    pub fn open_configured() -> Result<Disc, String> {
        #[cfg(target_arch = "wasm32")]
        if let Some(open) = PAGE_DISC.get() {
            return Disc::read_from(open()?);
        }
        if let Some(path) = PLAYER_DISC.get() {
            return Disc::open(path);
        }
        if let Ok((root, data)) = configured_data_dir() {
            let root = root.join(data);
            return Disc::open_folder_patched(&root, latest_patch_dir(&root));
        }
        let (root, iso) = configured_iso()?;
        let path = root.join(iso);
        if !path.exists() {
            return Err(format!(
                "no disc: {} does not exist. Dump your own and set [game] iso in kit.toml.",
                path.display()
            ));
        }
        Disc::open(&path)
    }

    /// Where `open_configured` looks for the disc, whether or not it is there: the shell keeps its
    /// settings beside it (P36). A data folder when one is configured, else the image.
    pub fn configured_path() -> Result<PathBuf, String> {
        #[cfg(target_arch = "wasm32")]
        if PAGE_DISC.get().is_some() {
            return Ok(PathBuf::from(PAGE_DISC_PATH));
        }
        if let Some(path) = PLAYER_DISC.get() {
            return Ok(path.clone());
        }
        if let Ok((root, data)) = configured_data_dir() {
            return Ok(root.join(data));
        }
        configured_image()
    }

    /// Every member of `MX.PSR`, in directory order.
    pub fn entries(&self) -> &[Entry] {
        &self.psr.entries
    }

    /// One member's bytes, by name (`tracks\sx01.res`), matched without regard to case or slash style.
    /// A patch member wins over the base one.
    pub fn member(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let want = normalise(name);
        let e = self
            .psr
            .entries
            .iter()
            .find(|e| normalise(&e.name) == want)
            .ok_or_else(|| format!("the game data has no member {name}"))?;
        if let Some(bytes) = self.patched(e)? {
            return Ok(bytes);
        }
        match &mut self.source {
            Source::Image { file, psr_at } => read_at(file, *psr_at + e.at, e.size as usize),
            Source::Folder { root } => {
                let path = root.join(e.path());
                std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))
            }
        }
    }

    /// Part of one member: `len` bytes from `at` into it, for a member too big to read whole (the
    /// 160 MB sound archive, P42). Short at the member's end.
    pub fn member_part(&mut self, name: &str, at: u64, len: usize) -> Result<Vec<u8>, String> {
        let want = normalise(name);
        let e = self
            .psr
            .entries
            .iter()
            .find(|e| normalise(&e.name) == want)
            .ok_or_else(|| format!("the game data has no member {name}"))?;
        if at >= e.size as u64 {
            return Err(format!("{name} has no byte {at}"));
        }
        let len = len.min((e.size as u64 - at) as usize);
        if let Some(patch) = &self.patch {
            let path = patch.join(e.path());
            if path.is_file() {
                return read_file_part(&path, at, len);
            }
        }
        match &mut self.source {
            Source::Image { file, psr_at } => read_at(file, *psr_at + e.at + at, len),
            Source::Folder { root } => read_file_part(&root.join(e.path()), at, len),
        }
    }

    /// A patch member's whole bytes for `e`, when the patch layer has one.
    fn patched(&self, e: &Entry) -> Result<Option<Vec<u8>>, String> {
        let Some(patch) = &self.patch else {
            return Ok(None);
        };
        let path = patch.join(e.path());
        if !path.is_file() {
            return Ok(None);
        }
        std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display())).map(Some)
    }

    /// One `.res` archive, unpacked far enough to read members out of it.
    pub fn res(&mut self, name: &str) -> Result<Res, String> {
        let bytes = self.member(name)?;
        let dir = game_sim::archive::Res::parse(&bytes)?;
        Ok(Res { members: Box::new(Archive { bytes, dir }) })
    }
}

/// What a track's files are read out of: a `.res` off the disc, or a mod's folder (MD2), whose loose
/// files are the members of the `.res` they were copied out of. Every loader takes a [`Res`], and a
/// `Res` is either, so the scene, terrain, collision and render loaders read a mod as they read the
/// disc.
pub trait Members: Send + Sync {
    /// Every member, in the order the source lists them.
    fn entries(&self) -> &[Entry];
    /// One of [`Members::entries`]' bytes.
    fn bytes(&self, e: &Entry) -> Result<Vec<u8>, String>;
}

/// A `.res` held in memory, with its directory parsed.
struct Archive {
    bytes: Vec<u8>,
    dir: game_sim::archive::Res,
}

impl Members for Archive {
    fn entries(&self) -> &[Entry] {
        &self.dir.entries
    }

    fn bytes(&self, e: &Entry) -> Result<Vec<u8>, String> {
        crate::tally::inflate();
        self.dir.read(&self.bytes, e)
    }
}

/// A folder of loose files standing in for a `.res` (MD2): each file is a member named by its path
/// under the folder, `\`-separated as the archives spell theirs, so `Env/MC01/MC01.scn` is the member
/// `Env\MC01\MC01.scn`. An entry's `at` is its index in [`Folder::files`].
struct Folder {
    entries: Vec<Entry>,
    files: Files,
}

/// Where a folder's bytes are: on the disk, read when asked for, or handed over whole — the browser's
/// storage, which has no file system to open a path in.
enum Files {
    Disk(PathBuf),
    Memory(Vec<Vec<u8>>),
    /// Read by the caller's function, by the member's path under the folder (`/`-separated): the
    /// browser's storage, which lists and reads a file without opening a path (P217).
    Reader(PathReader),
}

/// [`Res::reader`]'s reads.
type PathReader = Box<dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync>;

impl Members for Folder {
    fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn bytes(&self, e: &Entry) -> Result<Vec<u8>, String> {
        match &self.files {
            Files::Disk(root) => {
                let path = root.join(e.path());
                std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))
            }
            Files::Memory(files) => files
                .get(e.at as usize)
                .cloned()
                .ok_or_else(|| format!("the folder has no file {}", e.name)),
            Files::Reader(read) => read(&e.name.replace('\\', "/")),
        }
    }
}

/// An archive with one member's bytes swapped for others (V105, [`Res::with_member`]): every other
/// member is the archive's own, read from it as before.
struct Swapped {
    base: Box<dyn Members>,
    entries: Vec<Entry>,
    /// The swapped member's index in [`Swapped::entries`], and its new bytes.
    at: usize,
    bytes: Vec<u8>,
}

impl Members for Swapped {
    fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn bytes(&self, e: &Entry) -> Result<Vec<u8>, String> {
        match *e == self.entries[self.at] {
            true => Ok(self.bytes.clone()),
            false => self.base.bytes(e),
        }
    }
}

/// A `.res` archive, or a folder standing in for one, with its directory in memory.
pub struct Res {
    members: Box<dyn Members>,
}

impl Res {
    /// A folder on the disk, read as an archive (MD2): every file under it, at any depth, is a
    /// member. Two paths that differ only in case or slash style are an error, since every lookup
    /// folds both and could not tell them apart.
    pub fn folder(root: &Path) -> Result<Res, String> {
        let mut paths = Vec::new();
        walk(root, root, &mut paths)?;
        paths.sort();
        let entries = paths
            .into_iter()
            .enumerate()
            .map(|(i, (name, size))| Entry { name, at: i as u64, size })
            .collect();
        Res::of_folder(Folder { entries, files: Files::Disk(root.to_path_buf()) })
    }

    /// The same, out of files held in memory as `(path, bytes)`: what the browser's storage hands over.
    pub fn files(files: Vec<(String, Vec<u8>)>) -> Result<Res, String> {
        let mut entries = Vec::new();
        let mut bytes = Vec::new();
        for (i, (path, data)) in files.into_iter().enumerate() {
            entries.push(Entry { name: path.replace('/', "\\"), at: i as u64, size: data.len() as u32 });
            bytes.push(data);
        }
        Res::of_folder(Folder { entries, files: Files::Memory(bytes) })
    }

    /// The same, out of a listing of `(path, size)` whose bytes `read` gives by path when asked
    /// (P217): the browser's mods folder, read a file at a time as the disk's is.
    pub fn reader(files: Vec<(String, u32)>, read: impl Fn(&str) -> Result<Vec<u8>, String> + Send + Sync + 'static) -> Result<Res, String> {
        let mut files = files;
        files.sort();
        let entries = files
            .into_iter()
            .enumerate()
            .map(|(i, (path, size))| Entry { name: path.replace('/', "\\"), at: i as u64, size })
            .collect();
        Res::of_folder(Folder { entries, files: Files::Reader(Box::new(read)) })
    }

    fn of_folder(folder: Folder) -> Result<Res, String> {
        let mut seen = std::collections::HashMap::new();
        for e in &folder.entries {
            if let Some(was) = seen.insert(normalise(&e.name), &e.name) {
                return Err(format!("{was} and {} differ only in case", e.name));
            }
        }
        Ok(Res { members: Box::new(folder) })
    }

    /// Every member, in directory order.
    pub fn entries(&self) -> &[Entry] {
        self.members.entries()
    }

    /// The same archive with the member called `name` (matched as [`Res::read`] matches) holding
    /// `bytes` instead, in its place in the directory; an error when it has no such member. How a
    /// split screen rides a track with its `_ss` twin's `.toy` (V105).
    pub fn with_member(self, name: &str, bytes: Vec<u8>) -> Result<Res, String> {
        let want = normalise(name);
        let mut entries = self.entries().to_vec();
        let at = entries
            .iter()
            .position(|e| normalise(&e.name) == want)
            .ok_or_else(|| format!("the archive has no member {name}"))?;
        entries[at].size = bytes.len() as u32;
        Ok(Res { members: Box::new(Swapped { base: self.members, entries, at, bytes }) })
    }

    /// One member's bytes, by name, matched without regard to case or slash style.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        let want = normalise(name);
        let e = self
            .entries()
            .iter()
            .find(|e| normalise(&e.name) == want)
            .ok_or_else(|| format!("the archive has no member {name}"))?;
        self.members.bytes(e)
    }

    /// The first member whose name ends in `suffix` — how the scene's `SLT=bale_single_02` finds
    /// `geom\bale_single_02.psg` without knowing which directory the track keeps its models in. A
    /// member the suffix names whole (`appstart\cpresets.ini`) comes before one it only ends
    /// (`appstart\biplanecpresets.ini`), which a mod folder's sorted listing can put first.
    pub fn find_suffix(&self, suffix: &str) -> Option<&Entry> {
        let want = normalise(suffix);
        let whole = |n: &str| n == want || n.strip_suffix(want.as_str()).is_some_and(|d| d.ends_with('/'));
        let entries = self.entries();
        entries
            .iter()
            .find(|e| whole(&normalise(&e.name)))
            .or_else(|| entries.iter().find(|e| normalise(&e.name).ends_with(&want)))
    }

    /// The member `suffix` names whole, at a folder boundary: `tire.psm` finds `bike\tex\tire.psm`
    /// and never `tex\red_tire.psm` (MD67). [`Res::find_suffix`] falls back to the bare ending.
    pub fn find_whole(&self, suffix: &str) -> Option<&Entry> {
        let want = normalise(suffix);
        self.entries().iter().find(|e| {
            let n = normalise(&e.name);
            n == want || n.strip_suffix(want.as_str()).is_some_and(|d| d.ends_with('/'))
        })
    }

    /// `find_whole` and `read` in one step.
    pub fn read_whole(&self, suffix: &str) -> Result<Vec<u8>, String> {
        let e = self
            .find_whole(suffix)
            .ok_or_else(|| format!("the archive has no member named {suffix}"))?;
        self.members.bytes(e)
    }

    /// `find_suffix` and `read` in one step.
    pub fn read_suffix(&self, suffix: &str) -> Result<Vec<u8>, String> {
        let e = self
            .find_suffix(suffix)
            .ok_or_else(|| format!("the archive has no member ending in {suffix}"))?;
        self.members.bytes(e)
    }
}

/// Every file under `dir`, as `(path from root, \-separated; size)`.
fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, u32)>) -> Result<(), String> {
    let list = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for item in list {
        let item = item.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = item.path();
        let kind = item.file_type().map_err(|e| format!("{}: {e}", path.display()))?;
        if kind.is_dir() {
            walk(root, &path, out)?;
        } else if kind.is_file() {
            let size = item.metadata().map_err(|e| format!("{}: {e}", path.display()))?.len();
            let size = u32::try_from(size).map_err(|_| format!("{}: bigger than 4 GB", path.display()))?;
            let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
            let name = rel
                .components()
                .map(|c| c.as_os_str().to_str().ok_or_else(|| format!("{}: not UTF-8", path.display())))
                .collect::<Result<Vec<_>, _>>()?
                .join("\\");
            out.push((name, size));
        }
    }
    Ok(())
}

/// Where [`Disc::open_configured`] looks: `[game] iso` from the nearest `kit.toml`, joined to the
/// directory it was found in. The web shell's test hands this path to its stand-in for the browser.
/// A disc the player named ([`set_player_disc`]) comes before it.
pub fn configured_image() -> Result<PathBuf, String> {
    if let Some(path) = PLAYER_DISC.get() {
        return Ok(path.clone());
    }
    let (root, iso) = configured_iso()?;
    Ok(root.join(iso))
}

/// Names on this disc are spelled with either slash and in any case; comparisons fold both.
fn normalise(name: &str) -> String {
    name.replace('\\', "/").to_ascii_lowercase()
}

/// The disc a player named (P190): the shell's first argument, the path it remembered, or the one
/// the player picked. Set, it is the disc every [`Disc::open_configured`] opens, kit.toml or not.
static PLAYER_DISC: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Set the player's disc ([`PLAYER_DISC`]); the first one set stays.
pub fn set_player_disc(path: PathBuf) {
    let _ = PLAYER_DISC.set(path);
}

/// The nearest `kit.toml` in the working directory or above it: a dev checkout, or a folder set up
/// as one. Without one the shell is a player's (P190), its files in the per-user data folder.
pub fn kit_toml() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let toml = dir.join("kit.toml");
        if toml.is_file() {
            return Some(toml);
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// The browser's disc (P196): a page has no kit.toml and no file system, so it says once how to
/// open its own copy of the disc, and [`Disc::open_configured`] opens that every time it is asked.
#[cfg(target_arch = "wasm32")]
static PAGE_DISC: std::sync::OnceLock<fn() -> Result<Box<dyn Image>, String>> = std::sync::OnceLock::new();

/// Where the page's disc is said to be, for what is kept beside it: the page's own storage.
#[cfg(target_arch = "wasm32")]
pub const PAGE_DISC_PATH: &str = "/opfs/disc.iso";

/// Set the page's disc ([`PAGE_DISC`]); the first one set stays.
#[cfg(target_arch = "wasm32")]
pub fn set_page_disc(open: fn() -> Result<Box<dyn Image>, String>) {
    let _ = PAGE_DISC.set(open);
}

/// `(repo root, value as written)` for `key = "..."` in the nearest `kit.toml`, looked for in this
/// directory and its parents. Comment lines never count.
fn kit_value(key: &str) -> Result<(PathBuf, String), String> {
    let mut dir = std::env::current_dir().map_err(|e| e.to_string())?;
    loop {
        let toml = dir.join("kit.toml");
        if toml.is_file() {
            let text = std::fs::read_to_string(&toml).map_err(|e| format!("{}: {e}", toml.display()))?;
            for line in text.lines() {
                let line = line.trim();
                if line.starts_with('#') {
                    continue;
                }
                if let Some(rest) = line.strip_prefix(key)
                    && let Some(rest) = rest.trim_start().strip_prefix('=')
                {
                    let v = rest.split('#').next().unwrap_or("").trim();
                    let v = v.trim_matches('"').trim_matches('\'');
                    if !v.is_empty() {
                        return Ok((dir, v.to_string()));
                    }
                }
            }
            return Err(format!("{}: no [game] {key} = ... line", toml.display()));
        }
        if !dir.pop() {
            return Err("no kit.toml in this directory or any above it".to_string());
        }
    }
}

/// `(repo root, iso path as written)` from the nearest `kit.toml`.
fn configured_iso() -> Result<(PathBuf, String), String> {
    kit_value("iso")
}

/// `(repo root, data folder as written)` from the nearest `kit.toml`, when it names a data folder
/// instead of an image.
fn configured_data_dir() -> Result<(PathBuf, String), String> {
    kit_value("data_dir")
}

/// Scan one ISO 9660 directory extent for a file, returning its byte offset in the image.
fn find_in_directory(dir: &[u8], name: &str) -> Option<u64> {
    let mut at = 0usize;
    while at + 33 < dir.len() {
        let len = dir[at] as usize;
        if len == 0 {
            // The rest of this sector is padding; records never straddle one.
            at = (at / SECTOR as usize + 1) * SECTOR as usize;
            continue;
        }
        let name_len = dir[at + 32] as usize;
        if at + 33 + name_len <= dir.len() {
            let raw = &dir[at + 33..at + 33 + name_len];
            // "MX.PSR;1": the version suffix is part of the stored name.
            let got = String::from_utf8_lossy(raw);
            let got = got.split(';').next().unwrap_or("");
            if got.eq_ignore_ascii_case(name) {
                return Some(le32(&dir[at + 2..]) as u64 * SECTOR);
            }
        }
        at += len;
    }
    None
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn read_at(file: &mut Box<dyn Image>, at: u64, len: usize) -> Result<Vec<u8>, String> {
    crate::tally::read();
    file.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; len];
    let mut got = 0;
    while got < len {
        match file.read(&mut buf[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) => return Err(e.to_string()),
        }
    }
    buf.truncate(got);
    if buf.is_empty() {
        return Err(format!("read {len} bytes at {at}: nothing there"));
    }
    Ok(buf)
}

/// `len` bytes from `at` into a loose file, short at its end.
fn read_file_part(path: &Path, at: u64, len: usize) -> Result<Vec<u8>, String> {
    crate::tally::read();
    let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; len];
    let mut got = 0;
    while got < len {
        match file.read(&mut buf[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) => return Err(e.to_string()),
        }
    }
    buf.truncate(got);
    if buf.is_empty() {
        return Err(format!("read {len} bytes at {at} of {}: nothing there", path.display()));
    }
    Ok(buf)
}

/// A data folder's manifest (`manifest.json`) as the disc's directory: its `files` array, in order,
/// each `{"path": "Tracks/sx01.res", "size": 123}`. A small parser, no serde: this crate takes no
/// third-party dependencies, and the manifest is machine-written by the packager. Two paths that
/// differ only in case or slash style are an error, since every lookup folds both.
fn read_manifest_entries(path: &Path) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_manifest_entries(&text).ok_or_else(|| format!("{}: not a data manifest", path.display()))
}

fn parse_manifest_entries(text: &str) -> Option<Vec<Entry>> {
    // only the top-level `files` array is the directory: the manifest's later sections (chunks,
    // duplicate entries) name paths too, and must not become members
    let at = find_json_key(text, "files")?;
    let mut rest = text.get(at..)?.strip_prefix('[')?;
    let mut entries = Vec::new();
    let mut seen = std::collections::HashMap::new();
    loop {
        rest = rest.trim_start();
        if rest.starts_with(']') {
            break;
        }
        rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
        let obj = rest.strip_prefix('{')?;
        let (path, after) = json_string(&obj[find_json_key(obj, "path")?..])?;
        let size_at = find_json_key(after, "size")?;
        let (size, after_size) = json_number(&after[size_at..])?;
        let name = path.replace('/', "\\");
        if seen.insert(normalise(&name), name.clone()).is_some() {
            // two members the lookups cannot tell apart: refuse, as Res::folder does
            return None;
        }
        entries.push(Entry { name, at: entries.len() as u64, size });
        let end = after_size.find('}')?;
        rest = &after_size[end + 1..];
    }
    (!entries.is_empty()).then_some(entries)
}

/// The offset just past `"key":` in `s`, if `s` holds that key.
fn find_json_key<'a>(s: &'a str, key: &str) -> Option<usize> {
    let want = format!("\"{key}\"");
    let mut at = s.find(&want)?;
    loop {
        let after = s[at + want.len()..].trim_start();
        if let Some(rest) = after.strip_prefix(':') {
            return Some(s.len() - rest.trim_start().len());
        }
        at = s[at + want.len()..].find(&want).map(|n| at + want.len() + n)?;
    }
}

/// A JSON string at the start of `s` (after whitespace), and what follows it.
fn json_string(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 1..])),
            '\\' => match chars.next()?.1 {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => return None, // the packager writes plain ASCII paths
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

/// A JSON number at the start of `s` (after whitespace), and what follows it.
fn json_number(s: &str) -> Option<(u32, &str)> {
    let s = s.trim_start();
    let digits: usize = s.char_indices().take_while(|(_, c)| c.is_ascii_digit()).map(|(i, _)| i + 1).last().unwrap_or(0);
    if digits == 0 {
        return None;
    }
    s[..digits].parse().ok().map(|n| (n, &s[digits..]))
}

/// The newest `data-patch/<version>/` beside a data folder, by version name, if there is one.
fn latest_patch_dir(data: &Path) -> Option<PathBuf> {
    let dir = data.parent()?.join("data-patch");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.into_iter().next_back()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_record_is_found_by_name_without_its_version() {
        // One synthetic record: length 48, extent 100, 8-byte name "MX.PSR;1".
        let mut rec = vec![0u8; 48];
        rec[0] = 48;
        rec[2..6].copy_from_slice(&100u32.to_le_bytes());
        rec[32] = 8;
        rec[33..41].copy_from_slice(b"MX.PSR;1");
        assert_eq!(find_in_directory(&rec, "MX.PSR"), Some(100 * SECTOR));
        assert_eq!(find_in_directory(&rec, "OTHER"), None);
    }

    #[test]
    fn names_compare_across_slashes_and_case() {
        assert_eq!(normalise("Tracks\\SX01.res"), normalise("tracks/sx01.res"));
    }

    #[test]
    fn a_suffix_finds_the_file_it_names_whole_before_one_it_only_ends() {
        let files = ["appstart/biplanecpresets.ini", "appstart/cpresets.ini", "geom/BaleTHQ.psm"];
        let res = Res::files(files.iter().map(|f| (f.to_string(), f.as_bytes().to_vec())).collect()).unwrap();
        assert_eq!(res.read_suffix("cpresets.ini").unwrap(), b"appstart/cpresets.ini");
        assert_eq!(res.read_suffix("CPRESETS.INI").unwrap(), b"appstart/cpresets.ini");
        // With no whole name, the first that ends in it, as before.
        assert_eq!(res.read_suffix("thq.psm").unwrap(), b"geom/BaleTHQ.psm");
        assert_eq!(res.read_suffix("bale_single.psg").ok(), None);
    }

    #[test]
    fn a_swapped_member_reads_its_new_bytes_and_the_rest_their_own() {
        let files = ["tracks/free09/free09.toy", "tracks/free09/free09.scn"];
        let res = Res::files(files.iter().map(|f| (f.to_string(), f.as_bytes().to_vec())).collect()).unwrap();
        let res = res.with_member("TRACKS\\free09\\FREE09.TOY", b"split".to_vec()).unwrap();
        assert_eq!(res.read_suffix("free09.toy").unwrap(), b"split");
        assert_eq!(res.read("tracks\\free09\\free09.scn").unwrap(), b"tracks/free09/free09.scn");
        let names: Vec<(&str, u32)> = res.entries().iter().map(|e| (e.name.as_str(), e.size)).collect();
        assert_eq!(names, [("tracks\\free09\\free09.toy", 5), ("tracks\\free09\\free09.scn", 24)], "in its place, its new size");
        assert!(res.with_member("free09.trn", Vec::new()).is_err(), "no member to swap");
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("openmx-disc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A folder of extracted members with a manifest, in PSR order.
    fn folder_fixture(name: &str, members: &[(&str, &[u8])]) -> PathBuf {
        let root = scratch(name).join("data");
        for (path, bytes) in members {
            let p = root.join(path.replace('\\', "/"));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, bytes).unwrap();
        }
        let files: Vec<String> = members
            .iter()
            .map(|(p, b)| format!("{{\"path\": \"{}\", \"size\": {}}}", p.replace('\\', "/"), b.len()))
            .collect();
        let manifest = format!("{{\"package\": \"test\", \"serial\": \"SLUS-20767\", \"files\": [{}]}}", files.join(", "));
        std::fs::write(root.join(MANIFEST), manifest).unwrap();
        root
    }

    /// A `MX.PSR` holding `members`, directory first, each member on its own sector.
    fn psr_bytes(members: &[(&str, &[u8])]) -> Vec<u8> {
        let dir_len: usize = members.iter().map(|(n, _)| 12 + n.len()).sum();
        let mut sector = ((0x18 + dir_len) as u64 + 2047) / 2048;
        let mut sectors = Vec::new();
        for (_, bytes) in members {
            sectors.push(sector);
            sector += (bytes.len() as u64 + 2047) / 2048;
        }
        let mut out = Vec::new();
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(members.len() as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(dir_len as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for ((name, bytes), s) in members.iter().zip(&sectors) {
            out.extend_from_slice(&(name.len() as u32).to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            out.extend_from_slice(&(*s as u32).to_le_bytes());
        }
        for ((_, bytes), s) in members.iter().zip(&sectors) {
            let at = (*s * 2048) as usize;
            if out.len() < at {
                out.resize(at, 0);
            }
            out.extend_from_slice(bytes);
        }
        out
    }

    /// A minimal ISO 9660 image holding `psr` as `MX.PSR;1` in its root directory.
    fn iso_bytes(psr: &[u8]) -> Vec<u8> {
        let psr_sector = 20u64;
        let mut iso = vec![0u8; (psr_sector * 2048) as usize];
        let pvd = &mut iso[(16 * 2048) as usize..(17 * 2048) as usize];
        pvd[0] = 1;
        pvd[1..6].copy_from_slice(b"CD001");
        pvd[6] = 1;
        let root = &mut pvd[156..156 + 34];
        root[0] = 34;
        root[2..6].copy_from_slice(&17u32.to_le_bytes());
        root[6..10].copy_from_slice(&17u32.to_be_bytes());
        root[10..14].copy_from_slice(&2048u32.to_le_bytes());
        root[14..18].copy_from_slice(&2048u32.to_be_bytes());
        root[32] = 1;
        let dir = &mut iso[(17 * 2048) as usize..(18 * 2048) as usize];
        dir[0] = 42;
        dir[2..6].copy_from_slice(&(psr_sector as u32).to_le_bytes());
        dir[6..10].copy_from_slice(&(psr_sector as u32).to_be_bytes());
        dir[10..14].copy_from_slice(&(psr.len() as u32).to_le_bytes());
        dir[14..18].copy_from_slice(&(psr.len() as u32).to_be_bytes());
        dir[32] = 8;
        dir[33..41].copy_from_slice(b"MX.PSR;1");
        iso.extend_from_slice(psr);
        iso
    }

    #[test]
    fn a_folder_reads_members_in_manifest_order_whatever_the_case() {
        let members: &[(&str, &[u8])] = &[
            ("Tracks\\sx01.res", b"track one"),
            ("Aud\\audio.res", b"sound sound sound"),
            ("appstart.res", b"menu"),
        ];
        let root = folder_fixture("folder", members);
        let mut disc = Disc::open_folder(&root).unwrap();
        let names: Vec<(&str, u32)> = disc.entries().iter().map(|e| (e.name.as_str(), e.size)).collect();
        assert_eq!(names, [("Tracks\\sx01.res", 9), ("Aud\\audio.res", 17), ("appstart.res", 4)]);
        assert_eq!(disc.member("tracks/sx01.res").unwrap(), b"track one");
        assert_eq!(disc.member("TRACKS\\SX01.RES").unwrap(), b"track one");
        assert_eq!(disc.member_part("Aud\\audio.res", 6, 5).unwrap(), b"sound");
        assert_eq!(disc.member_part("aud/audio.res", 0, 99).unwrap(), b"sound sound sound", "short at the end");
        assert!(disc.member("nope.res").is_err());
        assert!(disc.member_part("appstart.res", 4, 1).is_err(), "past the end");
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn a_folder_and_an_iso_agree_member_for_member() {
        let members: &[(&str, &[u8])] = &[
            ("Tracks\\sx01.res", b"track one"),
            ("Aud\\audio.res", &[7u8; 5000]),
            ("appstart.res", b"menu"),
        ];
        let psr = psr_bytes(members);
        let dir = scratch("iso-equiv");
        let iso_path = dir.join("game.iso");
        std::fs::write(&iso_path, iso_bytes(&psr)).unwrap();
        let folder = folder_fixture("folder-equiv", members);
        let mut from_iso = Disc::open(&iso_path).unwrap();
        let mut from_folder = Disc::open_folder(&folder).unwrap();
        let names = |d: &Disc| d.entries().iter().map(|e| (e.name.clone(), e.size)).collect::<Vec<_>>();
        assert_eq!(names(&from_iso), names(&from_folder), "same members, same order, same sizes");
        for (name, bytes) in members {
            assert_eq!(from_iso.member(name).unwrap(), from_folder.member(name).unwrap(), "{name}");
            assert_eq!(from_folder.member(name).unwrap(), *bytes);
            assert_eq!(
                from_iso.member_part(name, 1, 4).unwrap(),
                from_folder.member_part(name, 1, 4).unwrap(),
                "{name} part"
            );
        }
        let _ = std::fs::remove_dir_all(dir);
        let _ = std::fs::remove_dir_all(folder.parent().unwrap());
    }

    #[test]
    fn a_patch_shadows_its_members_and_nothing_else() {
        let members: &[(&str, &[u8])] = &[("Tracks\\sx01.res", b"old track"), ("appstart.res", b"menu")];
        let root = folder_fixture("patch", members);
        let patch = root.parent().unwrap().join("data-patch").join("v1");
        let p = patch.join("Tracks/sx01.res");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"new track").unwrap();
        let mut disc = Disc::open_folder_patched(&root, Some(patch)).unwrap();
        assert_eq!(disc.member("tracks/sx01.res").unwrap(), b"new track");
        assert_eq!(disc.member_part("tracks/sx01.res", 4, 5).unwrap(), b"track");
        assert_eq!(disc.member("appstart.res").unwrap(), b"menu");
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn the_real_pack_opens_as_a_disc() {
        let Ok(pack) = std::env::var("OPENMX_DATA_PACK") else {
            println!("no OPENMX_DATA_PACK: skipping the real pack");
            return;
        };
        let pack = PathBuf::from(pack);
        let text = std::fs::read_to_string(pack.join("manifest.json")).unwrap();
        let entries = parse_manifest_entries(&text).unwrap();
        assert_eq!(entries.len(), 630);
        // the phone's layout: the manifest beside the files, so link the pack's files/ in flat
        let root = scratch("realpack-disc").join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("manifest.json"), &text).unwrap();
        for e in &entries {
            let to = root.join(e.path());
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::os::unix::fs::symlink(pack.join("files").join(e.path()), &to).unwrap();
        }
        let mut disc = Disc::open_folder(&root).unwrap();
        assert_eq!(disc.entries().len(), 630);
        let audio = disc.member("Aud\\audio.res").unwrap();
        let want = entries.iter().find(|e| e.name == "Aud\\audio.res").unwrap().size as usize;
        assert_eq!(audio.len(), want);
        assert_eq!(disc.member_part("Aud\\audio.res", 0, 64).unwrap(), audio[..64]);
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn a_manifests_trailing_sections_are_not_members() {
        // the real pack's manifest lists duplicate entries after `files`, with paths of their own:
        // they are records, not members, and must not join the directory (nor trip the duplicate check)
        let root = scratch("trailing").join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.txt"), b"a").unwrap();
        std::fs::write(
            root.join(MANIFEST),
            "{\"package\": \"mx-data-v1\", \"files\": [{\"index\": 0, \"path\": \"a.txt\", \"size\": 1}], \
             \"duplicate_entries\": [{\"index\": 1, \"path\": \"a.txt\", \"size\": 1, \"same_as_index\": 0}], \
             \"chunks\": [{\"name\": \"chunk-01.tar\", \"files\": [\"a.txt\"]}]}",
        )
        .unwrap();
        let disc = Disc::open_folder(&root).unwrap();
        assert_eq!(disc.entries().len(), 1);
        assert_eq!(disc.entries()[0].name, "a.txt");
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn a_manifest_with_two_names_differing_only_in_case_is_refused() {
        let root = scratch("case").join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.txt"), b"a").unwrap();
        std::fs::write(root.join("A.txt"), b"A").unwrap();
        std::fs::write(
            root.join(MANIFEST),
            "{\"files\": [{\"path\": \"a.txt\", \"size\": 1}, {\"path\": \"A.txt\", \"size\": 1}]}",
        )
        .unwrap();
        assert!(Disc::open_folder(&root).is_err());
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }

    #[test]
    fn a_folder_without_a_manifest_is_refused() {
        let root = scratch("nomanifest").join("data");
        std::fs::create_dir_all(&root).unwrap();
        assert!(Disc::open_folder(&root).is_err());
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
    }
}
