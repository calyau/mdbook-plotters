use crate::figure::digest;
use anyhow::{Context, Result, bail};
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

pub(crate) fn safe_component(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub(crate) fn relative(s: &str) -> Result<&Path> {
    let p = Path::new(s);
    if s.is_empty()
        || s.contains(['\\', ':', '\0'])
        || p.components()
            .any(|c| matches!(c, Component::RootDir | Component::Prefix(_)))
    {
        bail!("expected a relative local path");
    }
    Ok(p)
}

pub(crate) fn read_source(
    root: &Path,
    base: &Path,
    name: &str,
    allowed: &[PathBuf],
) -> Result<(String, Vec<u8>)> {
    use std::io::Read;
    let candidate = base.join(relative(name)?);
    let path = candidate
        .canonicalize()
        .context("source file not found or inaccessible")?;
    if !allowed.iter().any(|a| path.starts_with(a)) {
        bail!("source escapes allowed data roots");
    }
    if !path.is_file() {
        bail!("source must be a regular file");
    }
    let logical = path
        .strip_prefix(root)
        .context("source outside book root")?
        .to_str()
        .context("source path is not UTF-8")?
        .replace('\\', "/");
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(1_048_577)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 1_048_576 {
        bail!("source exceeds 1 MiB");
    }
    Ok((logical, bytes))
}

pub(crate) struct Asset {
    pub dir: PathBuf,
    pub stem: String,
    pub svg: Vec<u8>,
    pub data: Vec<u8>,
    pub png: Option<Vec<u8>>,
}

impl Asset {
    fn marker(&self) -> Vec<u8> {
        let mut marker = format!(
            "mdbook-plotters-v2\n{}\n{}\n{}\n",
            self.stem,
            digest(&self.svg),
            digest(&self.data)
        );
        if let Some(png) = &self.png {
            marker.push_str(&format!("{}\n", digest(png)));
        }
        marker.into_bytes()
    }
    pub fn files(&self) -> Vec<(PathBuf, &[u8])> {
        let mut files = vec![
            (
                self.dir.join(format!("{}.svg", self.stem)),
                self.svg.as_slice(),
            ),
            (
                self.dir.join(format!("{}.json", self.stem)),
                self.data.as_slice(),
            ),
        ];
        if let Some(png) = &self.png {
            files.push((self.dir.join(format!("{}.png", self.stem)), png.as_slice()));
        }
        files
    }
    pub fn validate(&self, root: &Path) -> Result<()> {
        let rel = self
            .dir
            .strip_prefix(root)
            .context("asset outside source root")?;
        let mut p = root.to_path_buf();
        for c in rel.components() {
            let Component::Normal(c) = c else {
                bail!("invalid asset directory");
            };
            p.push(c);
            match fs::symlink_metadata(&p) {
                Ok(m) if m.file_type().is_symlink() || !m.is_dir() => {
                    bail!("unsafe asset directory")
                }
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            }
        }
        let marker = self.dir.join(format!("{}.owner", self.stem));
        let marker_exists = match fs::symlink_metadata(&marker) {
            Ok(m) if m.file_type().is_symlink() || !m.is_file() => bail!("unsafe ownership marker"),
            Ok(_) => {
                if !matches_bytes(&marker, &self.marker())? {
                    bail!("conflicting ownership marker");
                }
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.into()),
        };
        for (path, bytes) in self.files() {
            match fs::symlink_metadata(&path) {
                Ok(m) if m.file_type().is_symlink() || !m.is_file() => {
                    bail!("unsafe asset destination")
                }
                Ok(_) if !marker_exists || !matches_bytes(&path, bytes)? => {
                    bail!("unowned or conflicting asset")
                }
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound && !marker_exists => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    bail!("incomplete owned asset")
                }
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
    pub fn install(&self, root: &Path) -> Result<()> {
        self.validate(root)?;
        fs::create_dir_all(&self.dir)?;
        self.validate(root)?;
        let marker = self.dir.join(format!("{}.owner", self.stem));
        if marker.exists() {
            return self.validate(root);
        }
        // Reserve ownership first. A failed install leaves an incomplete reservation,
        // which subsequent runs reject for inspection.
        let marker_bytes = self.marker();
        install_new(&marker, &marker_bytes)?;
        for (path, bytes) in self.files() {
            install_new(&path, bytes)?;
        }
        self.validate(root)
    }
}

// Check the size before opening and bound the read if the file changes.
fn matches_bytes(path: &Path, expected: &[u8]) -> Result<bool> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() != expected.len() as u64 {
        return Ok(false);
    }
    let mut actual = Vec::new();
    fs::File::open(path)?
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut actual)?;
    Ok(actual == expected)
}

fn install_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().context("missing asset directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}
