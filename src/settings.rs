use std::path::PathBuf;

use crate::fsops::data_dir;
use crate::theme::THEMES;

const RECENT: usize = 15;

#[derive(Clone, Copy, PartialEq)]
pub enum ViewMode {
    List,
    Grid,
    Map,
}

pub struct Settings {
    pub view: ViewMode,
    pub show_hidden: bool,
    pub preview: bool,
    pub favorites: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub theme: usize,
    pub folder_sizes: bool,
    pub update_check: bool,
    pub onedrive: bool,
    pub font: usize,
    pub language: String,
    pub frozen: bool,
    base: Vec<String>,
}

impl Settings {
    fn blank() -> Settings {
        Settings {
            view: ViewMode::List,
            show_hidden: false,
            preview: true,
            favorites: Vec::new(),
            recent: Vec::new(),
            theme: 0,
            folder_sizes: true,
            update_check: false,
            onedrive: true,
            font: 0,
            language: "auto".into(),
            frozen: false,
            base: Vec::new(),
        }
    }

    pub fn load() -> Settings {
        let mut s = Settings::blank();
        if let Ok(text) = std::fs::read_to_string(data_dir().join("settings.txt")) {
            s.read(&text);
        }
        s.base = s.lines();
        s
    }

    fn read(&mut self, text: &str) {
        let (mut look, mut theme, mut other) = (None, 0, 0);
        let s = self;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            match key {
                "view" => s.view = if value == "grid" { ViewMode::Grid } else { ViewMode::List },
                "hidden" => s.show_hidden = value == "1",
                "preview" => s.preview = value == "1",
                "fav" => s.favorites.push(PathBuf::from(value)),
                "recent" => s.recent.push(PathBuf::from(value)),
                "look" => look = THEMES.iter().position(|t| t.name == value),
                "theme" => theme = value.parse().unwrap_or(0),
                "other" => other = value.parse().unwrap_or(0),
                "folder_sizes" => s.folder_sizes = value == "1",
                "update_check" => s.update_check = value == "1",
                "onedrive" => s.onedrive = value == "1",
                "lang" => s.language = value.into(),
                "font" => s.font = value.parse().unwrap_or(0),
                _ => {}
            }
        }
        s.theme = look.or_else(|| from_old(theme)).or_else(|| from_old(other)).unwrap_or(0);
    }

    fn lines(&self) -> Vec<String> {
        let mut out = vec![
            format!("view={}", if self.view == ViewMode::Grid { "grid" } else { "list" }),
            format!("hidden={}", u8::from(self.show_hidden)),
            format!("preview={}", u8::from(self.preview)),
            format!("look={}", THEMES[self.theme.min(THEMES.len() - 1)].name),
            format!("folder_sizes={}", u8::from(self.folder_sizes)),
            format!("update_check={}", u8::from(self.update_check)),
            format!("onedrive={}", u8::from(self.onedrive)),
            format!("font={}", self.font),
            format!("lang={}", self.language),
        ];
        out.extend(self.favorites.iter().map(|p| format!("fav={}", p.display())));
        out.extend(self.recent.iter().map(|p| format!("recent={}", p.display())));
        out
    }

    pub fn save(&mut self) {
        if self.frozen {
            return;
        }
        let dir = data_dir();
        let file = dir.join("settings.txt");
        let disk = std::fs::read_to_string(&file).map_or_else(|_| self.base.clone(), |t| t.lines().map(String::from).collect());
        let out = merged(&self.base, &self.lines(), &disk);
        let list = |key: &str| out.iter().filter_map(|l| l.strip_prefix(key)).map(PathBuf::from).collect::<Vec<_>>();
        self.favorites = list("fav=");
        self.recent = list("recent=");
        let _ = std::fs::create_dir_all(&dir);
        let tmp = dir.join(format!("settings.{}.tmp", std::process::id()));
        if std::fs::write(&tmp, out.join("\n")).and_then(|_| std::fs::rename(&tmp, &file)).is_ok() {
            self.base = self.lines();
        }
    }

    pub fn remember(&mut self, path: &PathBuf) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.clone());
        self.recent.truncate(RECENT);
    }
}

fn merged(base: &[String], mine: &[String], disk: &[String]) -> Vec<String> {
    let key = |l: &String| l.split_once('=').map(|p| p.0.to_string());
    let of = |lines: &[String], k: &str| -> Vec<String> { lines.iter().filter(|l| l.starts_with(k)).cloned().collect() };
    let mut out: Vec<String> = mine
        .iter()
        .filter(|l| !l.starts_with("fav=") && !l.starts_with("recent="))
        .map(|l| if base.contains(l) { disk.iter().find(|d| key(d) == key(l)).unwrap_or(l) } else { l })
        .cloned()
        .collect();
    out.extend(of(disk, "fav=").into_iter().filter(|l| mine.contains(l) || !base.contains(l)));
    out.extend(of(mine, "fav=").into_iter().filter(|l| !base.contains(l) && !disk.contains(l)));

    let mut recent = of(disk, "recent=");
    if let Some(first) = of(mine, "recent=").into_iter().next()
        && Some(&first) != of(base, "recent=").first()
    {
        recent.retain(|l| *l != first);
        recent.insert(0, first);
    }
    out.extend(recent.into_iter().take(RECENT));
    out
}

fn from_old(number: usize) -> Option<usize> {
    match number {
        0..=4 => Some(number),
        5..=10 => None,
        _ => Some(number - 6).filter(|n| *n < THEMES.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_windows_keep_each_others_changes() {
        let v = |s: &str| s.split(' ').map(String::from).collect::<Vec<_>>();
        let base = v("hidden=0 font=0 fav=A fav=B recent=1 recent=2");
        let disk = v("hidden=1 font=0 fav=A fav=B fav=C recent=3 recent=1 recent=2");
        let mine = v("hidden=0 font=2 fav=B fav=D recent=2 recent=1");
        assert_eq!(merged(&base, &mine, &disk), v("hidden=1 font=2 fav=B fav=C fav=D recent=2 recent=3 recent=1"));
        assert_eq!(merged(&base, &base, &disk), disk);
        assert_eq!(merged(&base, &mine, &base), v("hidden=0 font=2 fav=B fav=D recent=2 recent=1"));
    }

    #[test]
    fn old_theme_numbers_find_their_theme() {
        let theme = |text: &str| {
            let mut s = Settings::blank();
            s.read(text);
            s.theme
        };
        assert_eq!(theme("theme=3\nother=5"), 3);
        assert_eq!(theme("theme=7\nother=2"), 2);
        assert_eq!(theme("theme=7\nother=9"), 0);
        assert_eq!(theme("theme=11"), 5);
        assert_eq!(theme("theme=99"), 0);
        assert_eq!(theme(&format!("look={}", THEMES[6].name)), 6);
        assert_eq!(theme("look=Nussbaum\ntheme=1"), 1);
    }
}
