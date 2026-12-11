//! The game's data pack: the extracted game files, downloaded inside the app.
//!
//! The pack lives in `data/` beside the app's other files (`settings.txt`, `mods/`), and is at once
//! the download's destination and the engine's source: [`game_render::disc::Disc::open_folder`]
//! reads it, and this module fills it. Its layout:
//!
//! ```text
//! <files>/
//!   data/                  the pack: one file per member of MX.PSR, named as the PSR spells them
//!     manifest.json        the pack's version, serial and files (sha256 per file and per chunk)
//!     .complete            only there once the pack is whole and verified
//!     Tracks/sx01.res ...
//!   data-patch/<version>/  a patch pack: the same layout, only the files it changes, shadowing base
//!   chunks/                downloaded chunks, kept as a cache so an update re-downloads only what moved
//!   data.tmp/              the pack being built, renamed to data/ whole once it verifies
//! ```
//!
//! The pack is fetched as chunks of ~16-32 MB, each named in the manifest with its sha256, so a cut
//! connection resumes where it stopped (HTTP Range) and a bad chunk is fetched again on its own. An
//! update fetches the new manifest, compares it with the local one and downloads only the chunks
//! whose sha256 moved; files of unchanged chunks are copied out of the old `data/`.
//!
//! A chunk is an uncompressed tar, as the packager writes it
//! (`work/data-pack/chunk_pack.py`, outside this repository): each file a regular entry, pax
//! extended headers skipped. The files are already deflate-compressed inside their `.res`, so the
//! tar adds no compression of its own.
//!
//! The manifest's home — where the app fetches `manifest.json` and the chunks — is
//! [`DEFAULT_DATA_BASE`], overridden by `OPENMX_DATA_BASE` (a local test server, or a new host).
//! The hosting of the pack itself is still to be decided; the default points at the release that
//! will carry `mx-data-v1` on this repository.

use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The pack's folder, under the app's files folder.
pub const DATA_DIR: &str = "data";
/// The manifest's name, inside the pack.
pub const MANIFEST: &str = "manifest.json";
/// The marker that says a pack is whole and verified.
pub const COMPLETE: &str = ".complete";
/// The patch layer's folder, beside the pack.
pub const PATCH_DIR: &str = "data-patch";
/// Downloaded chunks, kept as a cache.
const CHUNK_DIR: &str = "chunks";
/// The pack being built, renamed to [`DATA_DIR`] whole once it verifies.
const TMP_DIR: &str = "data.tmp";

/// Where the app fetches the pack: the `mx-data-v1` release's files on this repository, until the
/// pack's hosting is decided (then this moves, and `OPENMX_DATA_BASE` moves with it).
pub const DEFAULT_DATA_BASE: &str =
    "https://github.com/geansmith1233211-afk/mx-unleashed-android/releases/download/mx-data-v1";

/// The pack's base URL: `OPENMX_DATA_BASE` when set, else [`DEFAULT_DATA_BASE`].
pub fn base_url() -> String {
    std::env::var("OPENMX_DATA_BASE").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| DEFAULT_DATA_BASE.into())
}

/// The pack's folder under `dir` (the app's files folder).
pub fn data_root(dir: &Path) -> PathBuf {
    dir.join(DATA_DIR)
}

/// The newest patch folder (`data-patch/<version>/`) under `dir`, by version name, if there is one.
pub fn latest_patch(dir: &Path) -> Option<PathBuf> {
    let mut versions: Vec<PathBuf> = std::fs::read_dir(dir.join(PATCH_DIR))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions.into_iter().next_back()
}

/// One file of the pack.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct DataFile {
    /// `/`-separated, as the PSR spells it: `Tracks/sx01.res`.
    pub path: String,
    /// Its size in bytes.
    pub size: u64,
    /// Its sha256, hex.
    pub sha256: String,
}

/// One chunk of the pack: a slice of its files, fetched and checked as a unit.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Chunk {
    /// The chunk file's name, under the base URL.
    pub name: String,
    /// Its size in bytes.
    pub bytes: u64,
    /// Its sha256, hex.
    pub sha256: String,
    /// The files it carries, `/`-separated.
    pub files: Vec<String>,
}

/// A pack's manifest.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Manifest {
    /// The pack's version, `mx-data-v1`.
    pub package: String,
    /// The disc the pack came from, `SLUS-20767`.
    pub serial: String,
    /// Every file, in the PSR's own order.
    pub files: Vec<DataFile>,
    /// The chunks the files arrive in.
    #[serde(default)]
    pub chunks: Vec<Chunk>,
}

impl Manifest {
    /// A file's entry, by its `/`-separated path.
    pub fn file(&self, path: &str) -> Option<&DataFile> {
        self.files.iter().find(|f| f.path == path)
    }

    /// The chunk carrying `path`, if the manifest chunks it.
    pub fn chunk_of(&self, path: &str) -> Option<&Chunk> {
        self.chunks.iter().find(|c| c.files.iter().any(|f| f == path))
    }
}

/// The pack's manifest, read from `dir`'s `data/` — without checking the files are there.
pub fn read_manifest(dir: &Path) -> Result<Manifest, String> {
    let path = data_root(dir).join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether `dir`'s pack is whole: its manifest, its `.complete` marker and every file present at
/// its size. The sha256 check is [`verify`]'s, after a download.
pub fn validate(dir: &Path) -> Result<Manifest, String> {
    let manifest = read_manifest(dir)?;
    let root = data_root(dir);
    if !root.join(COMPLETE).is_file() {
        return Err(format!("{}: o pacote de dados ainda não está completo", root.display()));
    }
    for f in &manifest.files {
        let p = root.join(&f.path);
        let size = std::fs::metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?.len();
        if size != f.size {
            return Err(format!("{}: {} bytes, o manifesto diz {}", p.display(), size, f.size));
        }
    }
    Ok(manifest)
}

/// Whether `dir`'s pack is whole and every file matches the manifest's sha256.
pub fn verify(dir: &Path) -> Result<Manifest, String> {
    let manifest = validate(dir)?;
    verify_root(&data_root(dir), &manifest)?;
    Ok(manifest)
}

/// Whether every file under `root` matches `manifest`'s sha256.
fn verify_root(root: &Path, manifest: &Manifest) -> Result<(), String> {
    for f in &manifest.files {
        let p = root.join(&f.path);
        let got = sha256_file(&p)?;
        if got != f.sha256 {
            return Err(format!("{}: checksum não confere", p.display()));
        }
    }
    Ok(())
}

/// A file's sha256, hex, streamed.
fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut hash = sha2::Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hash.update(&buf[..n]),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        }
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The bytes free on `dir`'s filesystem, if the platform says (Android's `statvfs`): the download
/// checks it before it starts.
fn free_space(dir: &Path) -> Option<u64> {
    #[cfg(target_os = "android")]
    {
        openmx_android::free_space(dir)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = dir;
        None
    }
}

/// The chunks of `remote` that are not already good: one whose sha256 moved since `local`, or one
/// whose cached download is missing or bad.
pub fn needed_chunks<'a>(local: Option<&'a Manifest>, remote: &'a Manifest, cache: &Path) -> Vec<&'a Chunk> {
    remote
        .chunks
        .iter()
        .filter(|c| {
            let same = local.is_some_and(|l| {
                l.chunks.iter().any(|o| o.name == c.name && o.sha256 == c.sha256)
            });
            !same || !chunk_cached(cache, c)
        })
        .collect()
}

/// Whether `cache` holds a good copy of `chunk`.
fn chunk_cached(cache: &Path, chunk: &Chunk) -> bool {
    let p = cache.join(&chunk.name);
    std::fs::metadata(&p).is_ok_and(|m| m.len() == chunk.bytes) && sha256_file(&p).is_ok_and(|h| h == chunk.sha256)
}

/// The download, on a thread of its own: the pack fetched, checked and put in place under `dir`.
/// `shown(got, total)` hears the download's bytes; `status` hears what it is doing, in words.
/// Already whole and current is a no-op.
pub fn download_blocking(dir: &Path, shown: &dyn Fn(u64, u64), status: &dyn Fn(String)) -> Result<(), String> {
    let dir = dir.to_path_buf();
    match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt.block_on(download_pack(&dir, shown, status)),
        Err(e) => Err(e.to_string()),
    }
}

/// The download itself: the manifest, the chunks it still needs, the pack built in `data.tmp/`
/// and renamed whole. Any failure leaves the old pack as it was and no `data.tmp/`.
async fn download_pack(dir: &Path, shown: &dyn Fn(u64, u64), status: &dyn Fn(String)) -> Result<(), String> {
    // F83: a phone that locked itself would stop the download
    let _awake = crate::keep_awake::AWAKE.keep();
    status("Verificando os dados do jogo...".into());
    let base = base_url();
    let text = crate::update::fetch(&format!("{base}/{MANIFEST}"), 1 << 20).await?;
    let remote: Manifest = serde_json::from_slice(&text).map_err(|e| format!("{base}/{MANIFEST}: {e}"))?;
    // every file the manifest lists has to arrive in a chunk, or the pack can never be built
    if let Some(f) = remote.files.iter().find(|f| remote.chunk_of(&f.path).is_none()) {
        return Err(format!("{}: fora de qualquer parte do download", f.path));
    }
    let local = validate(dir).ok();
    if local.as_ref().is_some_and(|l| l.package == remote.package && l.chunks == remote.chunks) {
        return Ok(());
    }
    let cache = dir.join(CHUNK_DIR);
    let _ = std::fs::create_dir_all(&cache);
    let needed = needed_chunks(local.as_ref(), &remote, &cache);
    let to_fetch: u64 = needed.iter().map(|c| c.bytes).sum();
    // what the build will hold besides the download: the files of the chunks it fetches
    let to_extract: u64 = needed
        .iter()
        .flat_map(|c| &c.files)
        .filter_map(|f| remote.file(f))
        .map(|f| f.size)
        .sum();
    if let Some(free) = free_space(dir)
        && free < to_fetch + to_extract + (64 << 20)
    {
        return Err(format!(
            "Espaço livre insuficiente: o download precisa de mais {} MB.",
            (to_fetch + to_extract + (64 << 20) - free) >> 20
        ));
    }
    let total = to_fetch;
    // bytes already on disk in half-downloaded chunks count as progress, not as work left
    let mut got: u64 = needed
        .iter()
        .map(|c| std::fs::metadata(cache.join(&c.name).with_extension("part")).map(|m| m.len()).unwrap_or(0).min(c.bytes))
        .sum();
    for chunk in &needed {
        status(format!("Baixando os dados do jogo: {}...", chunk.name));
        let to = cache.join(&chunk.name);
        download_chunk(&format!("{base}/{}", chunk.name), &to, chunk, &mut got, total, shown).await?;
    }
    status("Montando os dados do jogo...".into());
    build_tmp(dir, &remote, local.as_ref(), &cache)?;
    status("Conferindo os dados do jogo...".into());
    // checked before the new pack takes the old one's place: a failure here leaves the old pack
    verify_root(&dir.join(TMP_DIR), &remote)?;
    activate(dir)?;
    Ok(())
}

/// `url` streamed into `to`, resuming its `.part` when there is one, and checked against the
/// manifest's sha256 for the chunk. `got` counts the download's bytes so far, `total` all of them.
async fn download_chunk(url: &str, to: &Path, chunk: &Chunk, got: &mut u64, total: u64, shown: &dyn Fn(u64, u64)) -> Result<(), String> {
    let part = to.with_extension("part");
    let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    let have = have.min(chunk.bytes);
    let mut hash = sha2::Sha256::new();
    if have > 0 {
        // the hash of what is already there, so the check at the end covers the whole chunk
        let bytes = std::fs::read(&part).map_err(|e| format!("{}: {e}", part.display()))?;
        let bytes = &bytes[..have as usize];
        hash.update(bytes);
        if bytes.len() as u64 != have {
            return Err(format!("{}: mudou durante o download", part.display()));
        }
    }
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .read_timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client.get(url).header("User-Agent", "openmx");
    if have > 0 {
        req = req.header("Range", format!("bytes={have}-"));
    }
    let mut r = req.send().await.map_err(|e| format!("{url}: {e}"))?;
    let resumed = r.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    if !r.status().is_success() {
        return Err(format!("{url}: {}", r.status()));
    }
    if have > 0 && !resumed {
        // the server ignored the Range: start the chunk over rather than append to a half
        hash = sha2::Sha256::new();
        *got = got.saturating_sub(have);
    }
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(resumed)
        .write(true)
        .truncate(!resumed)
        .open(&part)
        .map_err(|e| format!("{}: {e}", part.display()))?;
    let mut done = if resumed { have } else { 0 };
    while let Some(c) = r.chunk().await.map_err(|e| format!("download interrompido: {e}"))? {
        done += c.len() as u64;
        if done > chunk.bytes {
            return Err(format!("{url}: grande demais"));
        }
        hash.update(&c);
        out.write_all(&c).map_err(|e| format!("{}: {e}", part.display()))?;
        *got += c.len() as u64;
        shown(*got, total);
    }
    out.sync_all().map_err(|e| e.to_string())?;
    drop(out);
    if done != chunk.bytes {
        return Err(format!("{url}: parou em {} de {} bytes", done, chunk.bytes));
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if hex != chunk.sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(format!("{}: checksum não confere", chunk.name));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

/// The pack built in `data.tmp/`: changed chunks extracted from the cache, unchanged files copied
/// out of the old pack. Any failure leaves no `data.tmp/`.
fn build_tmp(dir: &Path, remote: &Manifest, local: Option<&Manifest>, cache: &Path) -> Result<(), String> {
    let tmp = dir.join(TMP_DIR);
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let root = data_root(dir);
    let r = (|| {
        for chunk in &remote.chunks {
            let unchanged = local.is_some_and(|l| {
                l.chunks.iter().any(|o| o.name == chunk.name && o.sha256 == chunk.sha256)
            });
            if unchanged {
                for name in &chunk.files {
                    let from = root.join(name);
                    let to = tmp.join(name);
                    if let Some(parent) = to.parent() {
                        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
                    }
                    std::fs::copy(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
                }
            } else {
                let bytes = std::fs::read(cache.join(&chunk.name))
                    .map_err(|e| format!("{}: {e}", cache.join(&chunk.name).display()))?;
                extract_chunk(&bytes, &tmp)?;
            }
        }
        let manifest = serde_json::to_string(remote).map_err(|e| e.to_string())?;
        std::fs::write(tmp.join(MANIFEST), manifest).map_err(|e| format!("{}: {e}", tmp.join(MANIFEST).display()))?;
        std::fs::write(tmp.join(COMPLETE), b"").map_err(|e| format!("{}: {e}", tmp.join(COMPLETE).display()))?;
        Ok(())
    })();
    if r.is_err() {
        let _ = std::fs::remove_dir_all(&tmp);
    }
    r
}

/// `data.tmp/` renamed whole over `data/`: the old pack is `data.old` until the new one is in
/// place, and put back when the rename fails.
fn activate(dir: &Path) -> Result<(), String> {
    let tmp = dir.join(TMP_DIR);
    let root = data_root(dir);
    let old = dir.join("data.old");
    let _ = std::fs::remove_dir_all(&old);
    if root.exists() {
        std::fs::rename(&root, &old).map_err(|e| format!("{}: {e}", root.display()))?;
    }
    if let Err(e) = std::fs::rename(&tmp, &root) {
        let _ = std::fs::rename(&old, &root);
        return Err(format!("{}: {e}", root.display()));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// A chunk's files written under `to`, creating folders as needed. A chunk is an uncompressed tar:
/// regular files are written, directories and pax extended headers are skipped, and a GNU longname
/// (`L`) or a pax `path=` record names the file that follows. Returns the names written.
pub fn extract_chunk(bytes: &[u8], to: &Path) -> Result<Vec<String>, String> {
    let mut at = 0usize;
    let mut out = Vec::new();
    let mut longname: Option<String> = None;
    let first = bytes.get(..512).ok_or("not a data chunk")?;
    if &first[257..262] != b"ustar" {
        return Err("not a data chunk".into());
    }
    while at + 512 <= bytes.len() {
        let h = &bytes[at..at + 512];
        if h.iter().all(|b| *b == 0) {
            break;
        }
        let name = header_str(h, 0, 100).ok_or("a data chunk's name is not text")?;
        let size = octal(h, 124, 12).ok_or("a data chunk's size is not a number")? as usize;
        let ty = h[156];
        let prefix = header_str(h, 345, 155).unwrap_or_default();
        let data_start = at + 512;
        let data_end = data_start.checked_add(size).ok_or("a data chunk cut short")?;
        let data = bytes.get(data_start..data_end).ok_or("a data chunk cut short")?;
        at = data_end + (512 - size % 512) % 512;
        match ty {
            b'x' | b'g' => {
                // a pax extended header: metadata for the next entry, not a file. A `path=` record
                // renames it (the packager only needs this past 100 characters, which no member is).
                if ty == b'x'
                    && let Some(p) = pax_path(data)
                {
                    longname = Some(p);
                }
            }
            b'L' => {
                longname = Some(
                    std::str::from_utf8(data)
                        .map_err(|_| "a data chunk's long name is not text")?
                        .trim_end_matches('\0')
                        .to_string(),
                );
            }
            b'0' | 0 => {
                let mut name = if !prefix.is_empty() { format!("{prefix}/{name}") } else { name };
                if let Some(long) = longname.take() {
                    name = long;
                }
                let name = name.strip_prefix("./").unwrap_or(&name).to_string();
                if name.contains("..") || name.starts_with('/') || name.is_empty() {
                    return Err(format!("a data chunk names {name}, outside its folder"));
                }
                let path = to.join(&name);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
                out.push(name);
            }
            _ => {
                // directories and anything else: nothing to write
                longname = None;
            }
        }
    }
    if at > bytes.len() || bytes[at..].iter().any(|b| *b != 0) {
        return Err("a data chunk cut short".into());
    }
    Ok(out)
}

/// A header's string field, up to its NUL.
fn header_str(h: &[u8], at: usize, len: usize) -> Option<String> {
    let raw = h.get(at..at + len)?;
    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
    std::str::from_utf8(&raw[..end]).ok().map(str::to_string)
}

/// A header's octal number field.
fn octal(h: &[u8], at: usize, len: usize) -> Option<u64> {
    let raw = h.get(at..at + len)?;
    let s: String = raw
        .iter()
        .take_while(|b| **b != 0 && **b != b' ')
        .map(|b| *b as char)
        .collect();
    u64::from_str_radix(s.trim(), 8).ok()
}

/// A pax extended header's `path=` record, if it has one (`"<len> path=<value>\n"`, repeated).
fn pax_path(data: &[u8]) -> Option<String> {
    let text = std::str::from_utf8(data).ok()?;
    for line in text.split('\n') {
        if let Some((_, rest)) = line.split_once(' ')
            && let Some(path) = rest.strip_prefix("path=")
        {
            return Some(path.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn sha(bytes: &[u8]) -> String {
        let mut h = sha2::Sha256::new();
        h.update(bytes);
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    fn manifest_json() -> &'static str {
        r#"{"package": "mx-data-v1", "serial": "SLUS-20767",
            "files": [{"path": "Tracks/sx01.res", "size": 9, "sha256": "x"},
                      {"path": "appstart.res", "size": 4, "sha256": "y"}],
            "chunks": [{"name": "chunk-00.bin", "bytes": 100, "sha256": "z",
                        "files": ["Tracks/sx01.res", "appstart.res"]}]}"#
    }

    #[test]
    fn a_manifest_parses_and_names_its_files() {
        let m: Manifest = serde_json::from_str(manifest_json()).unwrap();
        assert_eq!((m.package.as_str(), m.serial.as_str()), ("mx-data-v1", "SLUS-20767"));
        assert_eq!(m.file("Tracks/sx01.res").unwrap().size, 9);
        assert_eq!(m.chunk_of("appstart.res").unwrap().name, "chunk-00.bin");
        assert!(m.chunk_of("nope.res").is_none());
    }

    /// A minimal ustar tar holding `files`, as the packager writes its chunks (without the pax
    /// header Python's tarfile adds; [`tar_bytes_pax`] adds one).
    fn tar_bytes(files: &[(String, Vec<u8>)]) -> Vec<u8> {
        fn header(name: &str, size: u64, ty: u8) -> [u8; 512] {
            let mut h = [0u8; 512];
            h[0..name.len()].copy_from_slice(name.as_bytes());
            let oct = |h: &mut [u8; 512], at: usize, len: usize, v: u64| {
                let s = format!("{:0>width$o}", v, width = len - 1);
                h[at..at + len - 1].copy_from_slice(s.as_bytes());
            };
            oct(&mut h, 100, 8, 0o644);
            oct(&mut h, 108, 8, 0);
            oct(&mut h, 116, 8, 0);
            oct(&mut h, 124, 12, size);
            oct(&mut h, 136, 12, 0);
            h[156] = ty;
            h[257..263].copy_from_slice(b"ustar\0");
            h[148..156].copy_from_slice(b"        ");
            let sum: u32 = h.iter().map(|b| *b as u32).sum();
            let s = format!("{sum:06o}\0 ");
            h[148..156].copy_from_slice(s.as_bytes());
            h
        }
        let mut out = Vec::new();
        for (name, bytes) in files {
            out.extend_from_slice(&header(name, bytes.len() as u64, b'0'));
            out.extend_from_slice(bytes);
            out.extend(std::iter::repeat(0u8).take((512 - bytes.len() % 512) % 512));
        }
        out.extend(std::iter::repeat(0u8).take(1024));
        out
    }

    /// The same, with a pax extended header first, as Python's tarfile writes.
    fn tar_bytes_pax(files: &[(String, Vec<u8>)]) -> Vec<u8> {
        let mut out = Vec::new();
        let pax = b"30 path=Tracks/sx01.res\n";
        let mut h = [0u8; 512];
        h[0..14].copy_from_slice(b"././@PaxHeader");
        let oct = |h: &mut [u8; 512], at: usize, len: usize, v: u64| {
            let s = format!("{:0>width$o}", v, width = len - 1);
            h[at..at + len - 1].copy_from_slice(s.as_bytes());
        };
        oct(&mut h, 100, 8, 0o644);
        oct(&mut h, 124, 12, pax.len() as u64);
        h[156] = b'x';
        h[257..263].copy_from_slice(b"ustar\0");
        h[148..156].copy_from_slice(b"        ");
        let sum: u32 = h.iter().map(|b| *b as u32).sum();
        let s = format!("{sum:06o}\0 ");
        h[148..156].copy_from_slice(s.as_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(pax);
        out.extend(std::iter::repeat(0u8).take(512 - pax.len()));
        out.extend_from_slice(&tar_bytes(files));
        out
    }

    #[test]
    fn a_chunk_round_trips_and_a_cut_one_is_refused() {
        let files = [("Tracks/sx01.res".to_string(), b"track one".to_vec()), ("appstart.res".to_string(), b"menu".to_vec())];
        let bytes = tar_bytes(&files);
        let dir = std::env::temp_dir().join(format!("openmx-data-roundtrip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let names = extract_chunk(&bytes, &dir).unwrap();
        assert_eq!(names, ["Tracks/sx01.res", "appstart.res"]);
        assert_eq!(std::fs::read(dir.join("Tracks/sx01.res")).unwrap(), b"track one");
        assert_eq!(std::fs::read(dir.join("appstart.res")).unwrap(), b"menu");
        // a pax header first, as the real chunks have: skipped, the files still land
        let names = extract_chunk(&tar_bytes_pax(&files), &dir).unwrap();
        assert_eq!(names, ["Tracks/sx01.res", "appstart.res"]);
        assert!(extract_chunk(b"nope", &dir).is_err());
        assert!(extract_chunk(&bytes[..600], &dir).is_err(), "cut short in the first file");
        assert!(extract_chunk(&tar_bytes(&[("../escape".to_string(), b"x".to_vec())]), &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_update_needs_only_the_chunks_that_moved() {
        let dir = std::env::temp_dir().join(format!("openmx-data-needed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let cached = tar_bytes(&[("a".to_string(), b"0123456789".to_vec())]);
        let old = Manifest {
            package: "mx-data-v1".into(),
            serial: "SLUS-20767".into(),
            files: vec![],
            chunks: vec![
                Chunk { name: "chunk-00.bin".into(), bytes: cached.len() as u64, sha256: sha(&cached), files: vec!["a".into()] },
                Chunk { name: "chunk-01.bin".into(), bytes: 10, sha256: "bb".into(), files: vec!["b".into()] },
            ],
        };
        let mut new = old.clone();
        new.chunks[1].sha256 = "cc".into();
        new.chunks[1].bytes = 12;
        // the unchanged chunk is cached and good: only the moved one is needed
        std::fs::write(dir.join("chunk-00.bin"), &cached).unwrap();
        let needed = needed_chunks(Some(&old), &new, &dir);
        assert_eq!(needed.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["chunk-01.bin"]);
        // the same chunk, but its cache gone: it is needed again
        let _ = std::fs::remove_file(dir.join("chunk-00.bin"));
        let needed = needed_chunks(Some(&old), &new, &dir);
        assert_eq!(needed.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("openmx-data-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap()
    }

    /// A local server answering GETs, honouring Range with 206, from `files` (path → body).
    fn serve(files: HashMap<String, Vec<u8>>) -> String {
        use std::io::{BufRead, BufReader, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut c in l.incoming().flatten() {
                let mut r = BufReader::new(c.try_clone().unwrap());
                let mut line = String::new();
                let _ = r.read_line(&mut line);
                let mut range: Option<u64> = None;
                loop {
                    let mut h = String::new();
                    if r.read_line(&mut h).map_or(true, |n| n == 0) || h.trim().is_empty() {
                        break;
                    }
                    if let Some(v) = h.trim().to_ascii_lowercase().strip_prefix("range: bytes=") {
                        range = v.trim_end_matches('-').parse().ok();
                    }
                }
                let path = line.split_whitespace().nth(1).unwrap_or("/").to_string();
                let Some(body) = files.get(&path) else {
                    let _ = write!(c, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                };
                let (status, start) = match range {
                    Some(n) if n < body.len() as u64 => ("206 Partial Content", n as usize),
                    _ => ("200 OK", 0),
                };
                let body = &body[start..];
                let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = c.write_all(body);
            }
        });
        base
    }

    /// A chunk downloads whole, and a half-downloaded `.part` resumes where it stopped.
    #[test]
    fn a_chunk_downloads_and_resumes() {
        let rt = rt();
        let dir = scratch("chunk");
        let bytes = tar_bytes(&[("Tracks/sx01.res".to_string(), b"track one".to_vec())]);
        let chunk = Chunk { name: "chunk-00.bin".into(), bytes: bytes.len() as u64, sha256: sha(&bytes), files: vec!["Tracks/sx01.res".into()] };
        let base = serve([("/chunk-00.bin".to_string(), bytes.clone())].into());
        let to = dir.join("chunk-00.bin");
        let mut got = 0u64;
        rt.block_on(download_chunk(&format!("{base}/chunk-00.bin"), &to, &chunk, &mut got, chunk.bytes, &|_, _| {})).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), bytes);
        assert_eq!(got, chunk.bytes);

        // half there already: the resume finishes it, and counts only the new bytes
        let _ = std::fs::remove_file(&to);
        let half = bytes.len() / 2;
        std::fs::write(to.with_extension("part"), &bytes[..half]).unwrap();
        let mut got = 0u64;
        rt.block_on(download_chunk(&format!("{base}/chunk-00.bin"), &to, &chunk, &mut got, chunk.bytes, &|_, _| {})).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), bytes);
        assert_eq!(got, (bytes.len() - half) as u64);

        // a bad checksum is refused and leaves no chunk
        let bad = Chunk { sha256: "0".repeat(64), ..chunk.clone() };
        let e = rt.block_on(download_chunk(&format!("{base}/chunk-00.bin"), &dir.join("bad.bin"), &bad, &mut 0, bad.bytes, &|_, _| {})).unwrap_err();
        assert!(e.contains("checksum"), "{e}");
        assert!(!dir.join("bad.bin").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real pack, when `OPENMX_DATA_PACK` points at it (a checkout of the built pack, never in
    /// CI): its manifest parses with this module's structs, and a real chunk extracts with the
    /// files the manifest promises, hashes matching. Without the variable, a skip, as the
    /// disc-needing tests skip.
    #[test]
    fn the_real_pack_parses_and_extracts() {
        let Ok(pack) = std::env::var("OPENMX_DATA_PACK") else {
            println!("no OPENMX_DATA_PACK: skipping the real pack");
            return;
        };
        let pack = PathBuf::from(pack);
        let text = std::fs::read_to_string(pack.join(MANIFEST)).unwrap();
        let m: Manifest = serde_json::from_str(&text).unwrap();
        assert_eq!((m.package.as_str(), m.serial.as_str()), ("mx-data-v1", "SLUS-20767"));
        assert_eq!(m.files.len(), 630);
        assert_eq!(m.chunks.len(), 39);
        let first = &m.chunks[0];
        assert_eq!(first.name, "chunk-01.tar");
        let dir = scratch("realpack");
        let bytes = std::fs::read(pack.join("chunks").join(&first.name)).unwrap();
        assert_eq!(bytes.len() as u64, first.bytes);
        assert_eq!(sha(&bytes), first.sha256);
        let names = extract_chunk(&bytes, &dir).unwrap();
        assert_eq!(names.len(), first.files.len());
        for name in &names {
            let f = m.file(name).expect("a chunk file the manifest lists");
            assert_eq!(std::fs::metadata(dir.join(name)).unwrap().len(), f.size);
            assert_eq!(sha256_file(&dir.join(name)).unwrap(), f.sha256);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `validate` wants the marker and every file at its size; `verify` wants the hashes too.
    #[test]
    fn a_pack_validates_only_whole_and_matching() {
        let dir = scratch("validate");
        let root = data_root(&dir);
        std::fs::create_dir_all(root.join("Tracks")).unwrap();
        let a = b"track one";
        let b = b"menu";
        std::fs::write(root.join("Tracks").join("sx01.res"), a).unwrap();
        std::fs::write(root.join("appstart.res"), b).unwrap();
        let m = Manifest {
            package: "mx-data-v1".into(),
            serial: "SLUS-20767".into(),
            files: vec![
                DataFile { path: "Tracks/sx01.res".into(), size: a.len() as u64, sha256: sha(a) },
                DataFile { path: "appstart.res".into(), size: b.len() as u64, sha256: sha(b) },
            ],
            chunks: vec![],
        };
        std::fs::write(root.join(MANIFEST), serde_json::to_string(&m).unwrap()).unwrap();
        assert!(validate(&dir).is_err(), "no .complete yet");
        std::fs::write(root.join(COMPLETE), b"").unwrap();
        assert_eq!(validate(&dir).unwrap().package, "mx-data-v1");
        assert!(verify(&dir).is_ok());
        std::fs::write(root.join("appstart.res"), b"menus").unwrap();
        assert!(validate(&dir).is_err(), "wrong size");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
