use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::cli::{MAX_CYCLES, Mode};
use crate::menu::MenuSelection;

pub fn load() -> Option<MenuSelection> {
    let path = config_path()?;
    load_at(&path)
}

pub fn load_at(path: &Path) -> Option<MenuSelection> {
    let content = fs::read_to_string(path).ok()?;
    let mode = parse_last_mode(&content)?;
    parse(&content, mode)
}

pub fn load_for_mode(mode: Mode) -> Option<MenuSelection> {
    let path = config_path()?;
    load_for_mode_at(&path, mode)
}

pub fn load_for_mode_at(path: &Path, mode: Mode) -> Option<MenuSelection> {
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
    save_at(&path, selection)
}

pub fn save_at(path: &Path, selection: &MenuSelection) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let prefix = mode_prefix(selection.mode);
    let seconds_key = format!("{prefix}_seconds");
    let cycles_key = format!("{prefix}_cycles");
    let seconds_line = format!("{seconds_key}={}", selection.seconds);
    let cycles_line = format!("{cycles_key}={}", selection.cycles);
    let last_mode_line = format!("last_mode={prefix}");

    let mut lines: Vec<String> = fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|s| s.to_string())
        .collect();

    update_or_append(&mut lines, "last_mode", &last_mode_line);
    update_or_append(&mut lines, &seconds_key, &seconds_line);
    update_or_append(&mut lines, &cycles_key, &cycles_line);

    fs::write(path, lines.join("\n") + "\n")
}

/// The remembered Sound preference; `None` when it was never saved.
pub fn load_sound() -> Option<bool> {
    let path = config_path()?;
    load_sound_at(&path)
}

pub fn load_sound_at(path: &Path) -> Option<bool> {
    parse_sound(&fs::read_to_string(path).ok()?)
}

pub fn save_sound(sound: bool) -> io::Result<()> {
    let path = config_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "could not determine config directory",
        )
    })?;
    save_sound_at(&path, sound)
}

/// Stores the Sound preference as `sound=on` or `sound=off`. It applies to
/// every mode, so it has no mode prefix.
pub fn save_sound_at(path: &Path, sound: bool) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut lines: Vec<String> = fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|s| s.to_string())
        .collect();
    let value = if sound { "on" } else { "off" };
    update_or_append(&mut lines, SOUND_KEY, &format!("{SOUND_KEY}={value}"));
    fs::write(path, lines.join("\n") + "\n")
}

/// Resolve the `sound` key, letting the last occurrence win like `parse`
/// does. Anything but `on` or `off` counts as unset.
pub fn parse_sound(content: &str) -> Option<bool> {
    for line in content.lines().rev() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == SOUND_KEY {
            return match value.trim() {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            };
        }
    }
    None
}

const SOUND_KEY: &str = "sound";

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

/// Resolve `last_mode`, letting the last occurrence win like `parse` does.
pub fn parse_last_mode(content: &str) -> Option<Mode> {
    for line in content.lines().rev() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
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

pub fn parse(content: &str, mode: Mode) -> Option<MenuSelection> {
    let prefix = mode_prefix(mode);
    let seconds_key = format!("{prefix}_seconds");
    let cycles_key = format!("{prefix}_cycles");

    let mut seconds: Option<u64> = None;
    let mut cycles: Option<u32> = None;

    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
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
        cycles: cycles?.clamp(1, MAX_CYCLES),
        seconds: seconds?.max(1),
    })
}

/// Replace the first line for `key` and drop any later duplicates.
///
/// Parsing lets the last occurrence win, so leaving a stale duplicate after
/// the updated line would silently shadow the value just saved.
fn update_or_append(lines: &mut Vec<String>, key: &str, new_line: &str) {
    let matches_key = |line: &str| line.split_once('=').map(|(k, _)| k.trim()) == Some(key);
    if let Some(idx) = lines.iter().position(|l| matches_key(l)) {
        lines[idx] = new_line.to_string();
        let mut position = 0;
        lines.retain(|line| {
            let keep = position <= idx || !matches_key(line);
            position += 1;
            keep
        });
    } else {
        lines.push(new_line.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_config_path() -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        path.push(format!("hioh-persistence-{nanos}-{}", std::process::id()));
        path.push("last");
        path
    }

    #[test]
    fn roundtrip_box() {
        let path = temp_config_path();
        let original = MenuSelection {
            mode: Mode::Box,
            seconds: 6,
            cycles: 5,
        };
        save_at(&path, &original).unwrap();
        let loaded = load_at(&path).unwrap();
        assert_eq!(loaded.mode, Mode::Box);
        assert_eq!(loaded.seconds, 6);
        assert_eq!(loaded.cycles, 5);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn roundtrip_equal() {
        let path = temp_config_path();
        let original = MenuSelection {
            mode: Mode::Equal,
            seconds: 5,
            cycles: 3,
        };
        save_at(&path, &original).unwrap();
        let loaded = load_at(&path).unwrap();
        assert_eq!(loaded.mode, Mode::Equal);
        assert_eq!(loaded.seconds, 5);
        assert_eq!(loaded.cycles, 3);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn modes_are_independent() {
        let path = temp_config_path();
        save_at(
            &path,
            &MenuSelection {
                mode: Mode::Box,
                seconds: 6,
                cycles: 5,
            },
        )
        .unwrap();
        save_at(
            &path,
            &MenuSelection {
                mode: Mode::Equal,
                seconds: 5,
                cycles: 2,
            },
        )
        .unwrap();

        let loaded = load_at(&path).unwrap();
        // last_mode should be Equal since it was saved last.
        assert_eq!(loaded.mode, Mode::Equal);
        assert_eq!(loaded.seconds, 5);
        assert_eq!(loaded.cycles, 2);

        // Box settings should still be intact.
        let box_loaded = parse(&fs::read_to_string(&path).unwrap(), Mode::Box).unwrap();
        assert_eq!(box_loaded.seconds, 6);
        assert_eq!(box_loaded.cycles, 5);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn missing_file_returns_none() {
        let path = temp_config_path();
        assert!(load_at(&path).is_none());
    }

    #[test]
    fn parser_ignores_malformed_lines() {
        let content = "not_a_pair\nlast_mode=equal\nequal_seconds=5\nequal_cycles=2\n";
        let loaded = parse(content, Mode::Equal).unwrap();
        assert_eq!(loaded.mode, Mode::Equal);
        assert_eq!(loaded.seconds, 5);
        assert_eq!(loaded.cycles, 2);
    }

    #[test]
    fn parser_clamps_cycles_to_ninety_nine() {
        let content = "last_mode=box\nbox_seconds=4\nbox_cycles=100\n";
        let loaded = parse(content, Mode::Box).unwrap();
        assert_eq!(loaded.cycles, 99);
    }

    #[test]
    fn sound_roundtrips_without_touching_mode_settings() {
        let path = temp_config_path();
        assert_eq!(load_sound_at(&path), None);
        save_at(
            &path,
            &MenuSelection {
                mode: Mode::Box,
                seconds: 6,
                cycles: 5,
            },
        )
        .unwrap();
        save_sound_at(&path, true).unwrap();
        assert_eq!(load_sound_at(&path), Some(true));
        save_sound_at(&path, false).unwrap();
        assert_eq!(load_sound_at(&path), Some(false));

        let loaded = load_at(&path).unwrap();
        assert_eq!(loaded.mode, Mode::Box);
        assert_eq!(loaded.seconds, 6);
        assert_eq!(loaded.cycles, 5);
        let content = fs::read_to_string(&path).unwrap();
        assert_eq!(content.matches("sound=").count(), 1);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn sound_parser_lets_the_last_line_win_and_ignores_junk() {
        assert_eq!(parse_sound("sound=on\nsound=off\n"), Some(false));
        assert_eq!(parse_sound("sound = on\n"), Some(true));
        assert_eq!(parse_sound("sound=loud\n"), None);
        assert_eq!(parse_sound("last_mode=box\n"), None);
    }

    #[test]
    fn parse_last_mode_ignores_malformed_lines() {
        let content = "junk\nx=y\nlast_mode=box\n";
        assert_eq!(parse_last_mode(content), Some(Mode::Box));
    }
}
