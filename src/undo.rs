use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::kit::sprache::tr;
use crate::{bulk, fsops};
use crate::kit::sprache::tf;

pub type Pairs = Vec<(PathBuf, PathBuf)>;

fn key(p: &Path) -> String {
    p.to_string_lossy().to_lowercase()
}

pub fn plan_move(paths: &[PathBuf], dest: &Path) -> Pairs {
    let targets: Vec<(PathBuf, PathBuf)> = paths.iter().filter_map(|p| Some((dest.join(p.file_name()?), p.clone()))).collect();
    let mut seen = HashSet::new();
    let twice: HashSet<String> = targets.iter().filter(|(to, _)| !seen.insert(key(to))).map(|(to, _)| key(to)).collect();
    targets.into_iter().filter(|(to, _)| !to.exists() && !twice.contains(&key(to))).collect()
}

pub fn moved(mut planned: Pairs) -> Pairs {
    planned.retain(|(now, before)| now.exists() && !before.exists());
    planned
}

pub fn revert(pairs: &Pairs) -> Result<usize, String> {
    let current: HashSet<String> = pairs.iter().map(|(now, _)| key(now)).collect();
    for (now, before) in pairs {
        if !now.exists() {
            return Err(tf!("{} ist nicht mehr da", now.display()));
        }
        if before.exists() && !current.contains(&key(before)) {
            return Err(tf!("{} existiert schon", before.display()));
        }
    }
    let same_dir = pairs.iter().all(|(now, before)| now.parent() == before.parent());
    if same_dir {
        let planned: Vec<bulk::Planned> = pairs
            .iter()
            .map(|(now, before)| bulk::Planned {
                from: now.clone(),
                to: before.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                problem: None,
            })
            .collect();
        let (done, error) = bulk::apply(&planned);
        return match error {
            Some(e) => Err(e),
            None => Ok(done.len()),
        };
    }
    let mut groups: Vec<(&Path, Vec<PathBuf>)> = Vec::new();
    for (now, before) in pairs {
        let Some(dir) = before.parent() else { continue };
        match groups.iter_mut().find(|(d, _)| *d == dir) {
            Some((_, files)) => files.push(now.clone()),
            None => groups.push((dir, vec![now.clone()])),
        }
    }
    for (dir, files) in groups {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        if !fsops::transfer(&files, dir, true) {
            return Err(tr("Vorgang abgebrochen").into());
        }
    }
    Ok(pairs.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_and_rename_can_be_reverted() {
        let base = std::env::temp_dir().join(format!("kecks-undo-{}", std::process::id()));
        let (src, dst) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        let file = src.join("x.txt");
        std::fs::write(&file, "x").unwrap();

        let planned = plan_move(std::slice::from_ref(&file), &dst);
        assert!(fsops::transfer(std::slice::from_ref(&file), &dst, true));
        let pairs = moved(planned);
        assert_eq!(pairs.len(), 1);

        std::fs::write(&file, "neu").unwrap();
        assert!(revert(&pairs).is_err());
        assert!(plan_move(std::slice::from_ref(&file), &dst).is_empty());
        std::fs::remove_file(&file).unwrap();
        assert_eq!(revert(&pairs), Ok(1));
        assert!(file.exists() && !dst.join("x.txt").exists());

        let planned = plan_move(std::slice::from_ref(&file), &dst);
        assert!(fsops::transfer(std::slice::from_ref(&file), &dst, true));
        std::fs::remove_dir(&src).unwrap();
        assert_eq!(revert(&moved(planned)), Ok(1));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "x");

        let renamed = fsops::rename(&file, "X.txt").unwrap();
        assert_eq!(revert(&vec![(renamed, file.clone())]), Ok(1));
        assert_eq!(std::fs::read_dir(&src).unwrap().next().unwrap().unwrap().file_name(), "x.txt");
        std::fs::remove_dir_all(&base).unwrap();
    }
}
