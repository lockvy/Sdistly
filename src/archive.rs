//! Inspect member names and declared sizes without extracting archive contents.
use crate::vcs::normalize;
use anyhow::{Context, Result, bail, ensure};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::Path,
};

#[derive(Default, Debug)]
pub struct Inventory {
    pub files: BTreeMap<String, u64>,
    pub duplicates: Vec<String>,
    pub links: Vec<String>,
    pub prefix: String,
}
impl Inventory {
    fn add(&mut self, name: &str, size: u64, link: bool) -> Result<()> {
        let name = normalize(name)?;
        let (prefix, path) = name
            .split_once('/')
            .context("expected a single top-level sdist directory")?;
        if self.prefix.is_empty() {
            self.prefix = prefix.into()
        }
        ensure!(
            self.prefix == prefix,
            "multiple top-level directories in sdist"
        );
        if self.files.insert(path.into(), size).is_some() {
            self.duplicates.push(path.into())
        }
        if link {
            self.links.push(path.into())
        }
        Ok(())
    }
    fn tar(&mut self, r: impl Read) -> Result<()> {
        let mut tar = tar::Archive::new(r);
        for entry in tar.entries()? {
            let entry = entry?;
            let kind = entry.header().entry_type();
            if kind.is_dir() {
                continue;
            }
            let name = entry.path_bytes();
            self.add(
                std::str::from_utf8(&name)?,
                entry.size(),
                kind.is_symlink() || kind.is_hard_link(),
            )?;
        }
        io::copy(&mut tar.into_inner(), &mut io::sink())?;
        Ok(())
    }
    // zip's name index collapses duplicates. Traverse the validated central
    // directory a second time to retain repeated names, including ZIP64 sizes.
    fn zip(&mut self, file: File) -> Result<()> {
        let mut zip = zip::ZipArchive::new(BufReader::new(file))?;
        let start = zip.central_directory_start();
        let mut names = BTreeMap::new();
        for i in 0..zip.len() {
            let e = zip.by_index_raw(i)?;
            names.insert(
                e.name_raw().to_vec(),
                (e.name()?.into_owned(), e.size(), e.is_dir(), e.is_symlink()),
            );
        }
        let mut r = zip.into_inner();
        r.seek(SeekFrom::Start(start))?;
        loop {
            let mut h = [0; 46];
            r.read_exact(&mut h[..4])?;
            if h[..4] != *b"PK\x01\x02" {
                break;
            }
            r.read_exact(&mut h[4..])?;
            let field = |i| u16::from_le_bytes([h[i], h[i + 1]]);
            let mut raw = vec![0; field(28) as usize];
            r.read_exact(&mut raw)?;
            let (path, size, dir, link) = names.get(&raw).context("unknown ZIP entry")?;
            if !dir {
                self.add(path, *size, *link)?
            }
            r.seek_relative(i64::from(field(30)) + i64::from(field(32)))?;
        }
        Ok(())
    }
}
pub fn inspect(path: &Path) -> Result<Inventory> {
    let f = File::open(path).with_context(|| format!("cannot open archive {}", path.display()))?;
    let mut inv = Inventory::default();
    let name = path.to_string_lossy().to_lowercase();
    if name.ends_with(".zip") {
        inv.zip(f)?
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        inv.tar(flate2::read::GzDecoder::new(BufReader::new(f)))?
    } else if name.ends_with(".tar") {
        inv.tar(BufReader::new(f))?
    } else {
        bail!("expected a .tar.gz, .tgz, .tar or .zip sdist")
    }
    ensure!(!inv.files.is_empty(), "archive contains no files");
    Ok(inv)
}
