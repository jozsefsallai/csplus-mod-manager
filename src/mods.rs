use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use zip::read::ZipArchive;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModEntry {
    pub name: String,
    pub enabled: bool,
    pub categories: Vec<&'static str>,
}

const MOD_CATEGORY_GROUPS: &[(&[&str], &str)] = &[
    (&["arm", "bullet", "caret"], "Weapons & Bullets"),
    (&["boss"], "Bosses"),
    (&["expansion"], "Challenges"),
    (&["face", "graphic"], "Graphics"),
    (&["language"], "Translations"),
    (&["music"], "Soundtracks"),
    (&["mychar"], "Playable Character"),
    (&["npc"], "NPCs"),
    (&["season"], "Seasons"),
    (&["shader"], "Shaders"),
    (&["sound"], "SFX"),
    (&["stage"], "Stages"),
];

pub fn entry_mod_path(mods_dir: &Path, entry_name: &str) -> PathBuf {
    let p = Path::new(entry_name);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        mods_dir.join(entry_name)
    }
}

fn direct_child_name_under_mods_dir(mods_dir: &Path, entry_name: &str) -> Option<String> {
    let p = entry_mod_path(mods_dir, entry_name);
    if !p.is_dir() {
        return None;
    }
    let rel = p.strip_prefix(mods_dir).ok()?;
    let mut it = rel.components();
    let first = it.next()?;
    if it.next().is_some() {
        return None;
    }
    match first {
        std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
        _ => None,
    }
}

#[derive(Debug)]
pub struct ModManager {
    pub mods_dir: PathBuf,
    pub mods_txt: PathBuf,
    pub entries: Vec<ModEntry>,
    pub status: Option<String>,
}

impl ModManager {
    pub fn resolve_paths() -> Option<(PathBuf, PathBuf)> {
        let docs = dirs::document_dir()?;
        let mods_dir = docs.join("My Games").join("Cave Story+").join("Mods");
        let mods_txt = mods_dir.join("mods.txt");
        Some((mods_dir, mods_txt))
    }

    pub fn load(mods_dir: PathBuf, mods_txt: PathBuf) -> Result<Self> {
        fs::create_dir_all(&mods_dir)
            .with_context(|| format!("Failed to create {:?}", mods_dir))?;
        if !mods_txt.exists() {
            fs::write(&mods_txt, "").with_context(|| format!("Failed to create {:?}", mods_txt))?;
        }

        let mut m = Self {
            mods_dir,
            mods_txt,
            entries: Vec::new(),
            status: None,
        };
        m.refresh()?;
        Ok(m)
    }

    pub fn refresh(&mut self) -> Result<()> {
        let txt_content = fs::read_to_string(&self.mods_txt)
            .with_context(|| format!("Failed to read {:?}", self.mods_txt))?;

        let (from_txt, parse_warnings) = parse_mods_txt(&txt_content);
        let disk_folders = list_mod_folders(&self.mods_dir)?;

        let mut merged: Vec<ModEntry> = Vec::new();
        let mut dropped_from_txt: Vec<String> = Vec::new();

        for (name, enabled) in from_txt {
            let p = entry_mod_path(&self.mods_dir, &name);
            if p.is_dir() {
                merged.push(ModEntry {
                    name,
                    enabled,
                    categories: Vec::new(),
                });
            } else {
                dropped_from_txt.push(name);
            }
        }

        let claimed: HashSet<String> = merged
            .iter()
            .filter_map(|e| direct_child_name_under_mods_dir(&self.mods_dir, &e.name))
            .collect();

        let mut orphan_on_disk: Vec<String> = disk_folders
            .into_iter()
            .filter(|n| !claimed.contains(n))
            .collect();
        orphan_on_disk.sort();

        for name in orphan_on_disk {
            merged.push(ModEntry {
                name,
                enabled: false,
                categories: Vec::new(),
            });
        }

        for entry in &mut merged {
            let mod_path = entry_mod_path(&self.mods_dir, &entry.name);
            entry.categories = detect_categories(&mod_path);
        }

        self.entries = merged;
        self.save()?;

        let mut parts: Vec<String> = Vec::new();
        if !parse_warnings.is_empty() {
            parts.push(format!(
                "Skipped invalid lines in mods.txt: {}",
                parse_warnings.join(", ")
            ));
        }
        if !dropped_from_txt.is_empty() {
            parts.push(format!(
                "Removed mods.txt entries with missing folders: {}",
                dropped_from_txt.join(", ")
            ));
        }
        self.status = if parts.is_empty() {
            None
        } else {
            Some(parts.join(" | "))
        };

        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let mut out = String::new();
        for e in &self.entries {
            let prefix = if e.enabled { '+' } else { '-' };
            out.push(prefix);
            out.push(' ');
            out.push_str(&e.name);
            out.push('\n');
        }
        fs::write(&self.mods_txt, out)
            .with_context(|| format!("Failed to write {:?}", self.mods_txt))?;
        Ok(())
    }

    pub fn clear_status(&mut self) {
        self.status = None;
    }

    pub fn take_status(&mut self) -> Option<String> {
        self.status.take()
    }

    pub fn set_error(&mut self, msg: impl Into<String>) {
        self.status = Some(msg.into());
    }

    pub fn set_ok(&mut self, msg: impl Into<String>) {
        self.status = Some(msg.into());
    }

    pub fn enable(&mut self, index: usize) -> Result<()> {
        let Some(e) = self.entries.get_mut(index) else {
            return Ok(());
        };
        e.enabled = true;
        self.save()?;
        Ok(())
    }

    pub fn disable(&mut self, index: usize) -> Result<()> {
        let Some(e) = self.entries.get_mut(index) else {
            return Ok(());
        };
        e.enabled = false;
        self.save()?;
        Ok(())
    }

    pub fn remove(&mut self, index: usize) -> Result<()> {
        let Some(name) = self.entries.get(index).map(|e| e.name.clone()) else {
            return Ok(());
        };
        let folder = entry_mod_path(&self.mods_dir, &name);
        if folder.exists() {
            fs::remove_dir_all(&folder)
                .with_context(|| format!("Failed to remove {:?}", folder))?;
        }
        self.entries.remove(index);
        self.save()?;
        Ok(())
    }

    pub fn install_folder(&mut self, source: &Path) -> Result<()> {
        let Some(name_os) = source.file_name() else {
            anyhow::bail!("Could not read folder name");
        };
        let name = name_os.to_string_lossy().into_owned();

        let dest = self.mods_dir.join(&name);
        if dest.exists() {
            anyhow::bail!("A mod with this name already exists");
        }

        if !source.is_dir() {
            anyhow::bail!("Source is not a directory");
        }

        copy_dir_all(source, &dest)
            .with_context(|| format!("Failed to copy {:?} to {:?}", source, dest))?;

        self.entries.push(ModEntry {
            name,
            enabled: true,
            categories: Vec::new(),
        });
        self.save()?;
        self.refresh()?;
        Ok(())
    }

    pub fn install_zip(&mut self, zip_path: &Path) -> Result<()> {
        let file =
            File::open(zip_path).with_context(|| format!("Failed to open {:?}", zip_path))?;
        let mut archive = ZipArchive::new(file).context("Failed to read ZIP archive")?;

        if archive.len() == 0 {
            anyhow::bail!("ZIP archive is empty");
        }

        let (target_name, strip_first_component) = analyze_zip_root(&mut archive, zip_path)?;

        let dest = self.mods_dir.join(&target_name);
        if dest.exists() {
            anyhow::bail!("A mod with this name already exists");
        }

        fs::create_dir_all(&dest).with_context(|| format!("Failed to create {:?}", dest))?;

        extract_zip_archive(&mut archive, &dest, strip_first_component)
            .context("Failed to extract ZIP")?;

        self.entries.push(ModEntry {
            name: target_name,
            enabled: true,
            categories: Vec::new(),
        });
        self.save()?;
        self.refresh()?;
        Ok(())
    }
}

fn detect_categories(mod_folder: &Path) -> Vec<&'static str> {
    if !mod_folder.is_dir() {
        return Vec::new();
    }

    let Ok(read_dir) = fs::read_dir(mod_folder) else {
        return Vec::new();
    };

    let mut folder_names: HashSet<String> = HashSet::new();
    for ent in read_dir.flatten() {
        let path = ent.path();
        if !path.is_dir() {
            continue;
        }
        let normalized = ent.file_name().to_string_lossy().to_ascii_lowercase();
        folder_names.insert(normalized);
    }

    let mut categories = Vec::new();
    for (aliases, label) in MOD_CATEGORY_GROUPS {
        if aliases.iter().any(|alias| folder_names.contains(*alias)) {
            categories.push(*label);
        }
    }

    categories
}

fn is_reserved_mod_content_folder(folder_name_lower: &str) -> bool {
    MOD_CATEGORY_GROUPS.iter().any(|(aliases, _)| {
        aliases
            .iter()
            .any(|alias| alias.eq_ignore_ascii_case(folder_name_lower))
    })
}

fn parse_mods_txt(content: &str) -> (Vec<(String, bool)>, Vec<String>) {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();

    for (line_no, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let rest = trimmed.trim_start();
        let mut chars = rest.chars();
        let Some(sign) = chars.next() else {
            continue;
        };

        let enabled = match sign {
            '+' => true,
            '-' => false,
            _ => {
                warnings.push(format!("line {}", line_no + 1));
                continue;
            }
        };

        let name = rest[1..].trim().to_string();
        if name.is_empty() {
            warnings.push(format!("line {}", line_no + 1));
            continue;
        }

        entries.push((name, enabled));
    }

    (entries, warnings)
}

fn list_mod_folders(mods_dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    let read_dir =
        fs::read_dir(mods_dir).with_context(|| format!("Failed to read {:?}", mods_dir))?;

    for ent in read_dir {
        let ent = ent?;
        let path = ent.path();
        let file_name = ent.file_name();
        if file_name == "mods.txt" {
            continue;
        }
        if path.is_dir() {
            names.push(file_name.to_string_lossy().into_owned());
        }
    }

    Ok(names)
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for ent in fs::read_dir(src)? {
        let ent = ent?;
        let ty = ent.file_type()?;
        let src_path = ent.path();
        let dst_path = dst.join(ent.file_name());
        if ty.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else {
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src_path, &dst_path)?;
        }
    }
    Ok(())
}

fn analyze_zip_root<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    zip_path: &Path,
) -> Result<(String, bool)> {
    let mut first_components: Vec<String> = Vec::new();
    let mut has_top_level_file = false;

    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        let Some(enclosed) = file.enclosed_name() else {
            continue;
        };

        let mut comps: Vec<_> = enclosed
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();

        while comps.last().map(|s| s.is_empty()).unwrap_or(false) {
            comps.pop();
        }

        if comps.is_empty() {
            continue;
        }

        if comps.len() == 1 && !file.is_dir() {
            has_top_level_file = true;
        }

        first_components.push(comps[0].clone());
    }

    if first_components.is_empty() {
        anyhow::bail!("ZIP has no extractable file paths");
    }

    let unique: HashSet<&str> = first_components.iter().map(|s| s.as_str()).collect();

    if unique.len() == 1 {
        let root = first_components[0].clone();
        let root_lc = root.to_ascii_lowercase();
        if !root.is_empty() && !has_top_level_file && !is_reserved_mod_content_folder(&root_lc) {
            return Ok((root, true));
        }
    }

    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow!("Could not derive mod name from ZIP file name"))?;

    Ok((stem, false))
}

fn extract_zip_archive<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    dest: &Path,
    strip_first_component: bool,
) -> Result<()> {
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let Some(enclosed) = file.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };

        let relative = if strip_first_component {
            let mut comps: Vec<_> = enclosed.components().collect();
            if comps.is_empty() {
                continue;
            }
            comps.remove(0);
            comps.into_iter().collect::<PathBuf>()
        } else {
            enclosed
        };

        let out_path = dest.join(&relative);

        if file.name().ends_with('/') || relative.as_os_str().is_empty() {
            fs::create_dir_all(&out_path)?;
            continue;
        }

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut outfile = File::create(&out_path)?;
        std::io::copy(&mut file, &mut outfile)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parse_mods_txt_basic() {
        let (entries, w) = parse_mods_txt("+ A\n- B\n");
        assert!(w.is_empty());
        assert_eq!(entries, vec![("A".into(), true), ("B".into(), false)]);
    }

    #[test]
    fn parse_mods_txt_skips_bad_lines() {
        let (entries, w) = parse_mods_txt("+ Good\nbad\n- Also\n");
        assert_eq!(entries, vec![("Good".into(), true), ("Also".into(), false)]);
        assert!(!w.is_empty());
    }

    #[test]
    fn parse_mods_txt_absolute_windows_style() {
        let (entries, w) = parse_mods_txt("+ C:\\Games\\MyMod\n");
        assert!(w.is_empty());
        assert_eq!(entries, vec![(r"C:\Games\MyMod".into(), true)]);
    }

    #[test]
    fn entry_mod_path_relative_vs_absolute() {
        let mods = Path::new(r"C:\Docs\Mods");
        assert_eq!(
            entry_mod_path(mods, "Foo"),
            PathBuf::from(r"C:\Docs\Mods\Foo")
        );
        assert_eq!(
            entry_mod_path(mods, r"D:\Other\Bar"),
            PathBuf::from(r"D:\Other\Bar")
        );
    }

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock before UNIX_EPOCH")
            .as_nanos();
        p.push(format!(
            "csplus_mod_manager_{prefix}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&p).expect("failed to create temp directory");
        p
    }

    #[test]
    fn detect_categories_is_case_insensitive_and_deduplicates() {
        let root = unique_temp_dir("detect_categories");
        let mod_dir = root.join("ExampleMod");
        fs::create_dir_all(&mod_dir).expect("failed to create mod directory");
        fs::create_dir_all(mod_dir.join("Arm")).expect("failed to create Arm");
        fs::create_dir_all(mod_dir.join("BULLET")).expect("failed to create BULLET");
        fs::create_dir_all(mod_dir.join("graphic")).expect("failed to create graphic");
        fs::create_dir_all(mod_dir.join("npc")).expect("failed to create npc");
        fs::create_dir_all(mod_dir.join("misc")).expect("failed to create misc");
        fs::write(mod_dir.join("sound.txt"), "not a directory").expect("failed to create file");

        let categories = detect_categories(&mod_dir);
        assert_eq!(categories, vec!["Weapons & Bullets", "Graphics", "NPCs"]);

        let empty_mod_dir = root.join("EmptyMod");
        fs::create_dir_all(&empty_mod_dir).expect("failed to create empty mod directory");
        assert!(detect_categories(&empty_mod_dir).is_empty());

        fs::remove_dir_all(&root).expect("failed to remove temp directory");
    }

    fn make_zip(entries: &[(&str, bool)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));

        for (path, is_dir) in entries {
            if *is_dir {
                writer
                    .add_directory(*path, zip::write::SimpleFileOptions::default())
                    .expect("failed to add directory to zip");
            } else {
                writer
                    .start_file(*path, zip::write::SimpleFileOptions::default())
                    .expect("failed to start zip file");
                writer
                    .write_all(b"test")
                    .expect("failed to write zip file content");
            }
        }

        writer.finish().expect("failed to finish zip").into_inner()
    }

    #[test]
    fn analyze_zip_root_uses_wrapped_root_folder() {
        let bytes = make_zip(&[("Example Mod/data.txt", false)]);
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("failed to read zip");

        let (name, strip) =
            analyze_zip_root(&mut archive, Path::new("example.zip")).expect("analyze failed");

        assert_eq!(name, "Example Mod");
        assert!(strip);
    }

    #[test]
    fn analyze_zip_root_uses_zip_stem_for_flat_layout() {
        let bytes = make_zip(&[("Arm/data.txt", false), ("Npc/data.txt", false)]);
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("failed to read zip");

        let (name, strip) =
            analyze_zip_root(&mut archive, Path::new("example.zip")).expect("analyze failed");

        assert_eq!(name, "example");
        assert!(!strip);
    }

    #[test]
    fn analyze_zip_root_treats_reserved_single_folder_as_flat() {
        let bytes = make_zip(&[("Season/season.tbl", false)]);
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("failed to read zip");

        let (name, strip) =
            analyze_zip_root(&mut archive, Path::new("example.zip")).expect("analyze failed");

        assert_eq!(name, "example");
        assert!(!strip);
    }

    #[test]
    fn analyze_zip_root_treats_top_level_file_as_flat() {
        let bytes = make_zip(&[("readme.txt", false)]);
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("failed to read zip");

        let (name, strip) =
            analyze_zip_root(&mut archive, Path::new("example.zip")).expect("analyze failed");

        assert_eq!(name, "example");
        assert!(!strip);
    }
}
