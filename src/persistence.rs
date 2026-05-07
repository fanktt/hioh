use std::fs;
use std::io;
use std::path::PathBuf;

use crate::cli::Mode;
use crate::menu::MenuSelection;

pub fn load() -> Option<MenuSelection> {
    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;
    let mode = parse_last_mode(&content)?;
    parse(&content, mode)
}

pub fn load_for_mode(mode: Mode) -> Option<MenuSelection> {
    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;
    parse(&content, mode)
}

pub fn save(selection: &MenuSelection) -> io::Result<()> {
    let path = config_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "could not determine config directory",
        )
    })?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let prefix = mode_prefix(selection.mode);
    let seconds_key = format!("{prefix}_seconds");
    let cycles_key = format!("{prefix}_cycles");
    let seconds_line = format!("{seconds_key}={}", selection.seconds);
    let cycles_line = format!("{cycles_key}={}", selection.cycles);
    let last_mode_line = format!("last_mode={prefix}");

    let mut lines: Vec<String> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(|s| s.to_string())
        .collect();

    update_or_append(&mut lines, "last_mode", &last_mode_line);
    update_or_append(&mut lines, &seconds_key, &seconds_line);
    update_or_append(&mut lines, &cycles_key, &cycles_line);

    fs::write(&path, lines.join("\n") + "\n")
}

fn config_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("hioh")
            .join("last"),
    )
}

fn mode_prefix(mode: Mode) -> &'static str {
    match mode {
        Mode::Box => "box",
        Mode::Equal => "equal",
        Mode::FourSevenEight => "478",
    }
}

fn parse_last_mode(content: &str) -> Option<Mode> {
    for line in content.lines() {
        let (key, value) = line.split_once('=')?;
        if key.trim() == "last_mode" {
            return Some(match value.trim() {
                "box" => Mode::Box,
                "equal" => Mode::Equal,
                "478" => Mode::FourSevenEight,
                _ => return None,
            });
        }
    }
    None
}

fn parse(content: &str, mode: Mode) -> Option<MenuSelection> {
    let prefix = mode_prefix(mode);
    let seconds_key = format!("{prefix}_seconds");
    let cycles_key = format!("{prefix}_cycles");

    let mut seconds: Option<u64> = None;
    let mut cycles: Option<u32> = None;

    for line in content.lines() {
        let (key, value) = line.split_once('=')?;
        let key = key.trim();
        let value = value.trim();
        if key == seconds_key {
            seconds = Some(value.parse().ok()?);
        } else if key == cycles_key {
            cycles = Some(value.parse().ok()?);
        }
    }

    Some(MenuSelection {
        mode,
        cycles: cycles?.max(1),
        seconds: seconds?.max(1),
    })
}

fn update_or_append(lines: &mut Vec<String>, key: &str, new_line: &str) {
    if let Some(idx) = lines
        .iter()
        .position(|l| l.split_once('=').map(|(k, _)| k.trim()) == Some(key))
    {
        lines[idx] = new_line.to_string();
    } else {
        lines.push(new_line.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static FILE_LOCK: Mutex<()> = Mutex::new(());

    fn clear_file() {
        let _ = fs::write(config_path().unwrap(), "");
    }

    #[test]
    fn roundtrip_box() {
        let _guard = FILE_LOCK.lock().unwrap();
        clear_file();
        let original = MenuSelection {
            mode: Mode::Box,
            seconds: 6,
            cycles: 5,
        };
        save(&original).unwrap();
        let loaded = load().unwrap();
        assert_eq!(loaded.mode, Mode::Box);
        assert_eq!(loaded.seconds, 6);
        assert_eq!(loaded.cycles, 5);
    }

    #[test]
    fn roundtrip_equal() {
        let _guard = FILE_LOCK.lock().unwrap();
        clear_file();
        let original = MenuSelection {
            mode: Mode::Equal,
            seconds: 5,
            cycles: 3,
        };
        save(&original).unwrap();
        let loaded = load().unwrap();
        assert_eq!(loaded.mode, Mode::Equal);
        assert_eq!(loaded.seconds, 5);
        assert_eq!(loaded.cycles, 3);
    }

    #[test]
    fn modes_are_independent() {
        let _guard = FILE_LOCK.lock().unwrap();
        clear_file();
        save(&MenuSelection {
            mode: Mode::Box,
            seconds: 6,
            cycles: 5,
        })
        .unwrap();
        save(&MenuSelection {
            mode: Mode::Equal,
            seconds: 5,
            cycles: 2,
        })
        .unwrap();

        let loaded = load().unwrap();
        // last_mode should be Equal since it was saved last.
        assert_eq!(loaded.mode, Mode::Equal);
        assert_eq!(loaded.seconds, 5);
        assert_eq!(loaded.cycles, 2);

        // Box settings should still be intact.
        let box_loaded = parse(
            &fs::read_to_string(config_path().unwrap()).unwrap(),
            Mode::Box,
        )
        .unwrap();
        assert_eq!(box_loaded.seconds, 6);
        assert_eq!(box_loaded.cycles, 5);
    }

    #[test]
    fn missing_file_returns_none() {
        let _guard = FILE_LOCK.lock().unwrap();
        clear_file();
        assert!(load().is_none());
    }
}
