use std::fs;
use std::io;
use std::path::PathBuf;

use crate::cli::Mode;
use crate::menu::MenuSelection;

pub fn load() -> Option<MenuSelection> {
    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;
    parse(&content)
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
    fs::write(&path, serialize(selection))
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

fn serialize(selection: &MenuSelection) -> String {
    let mode_str = match selection.mode {
        Mode::Box => "box",
        Mode::Equal => "equal",
        Mode::FourSevenEight => "478",
    };
    format!(
        "mode={mode_str}\nseconds={}\ncycles={}\n",
        selection.seconds, selection.cycles
    )
}

fn parse(content: &str) -> Option<MenuSelection> {
    let mut mode = None;
    let mut seconds = 4u64;
    let mut cycles = 3u32;

    for line in content.lines() {
        let (key, value) = line.split_once('=')?;
        match key.trim() {
            "mode" => {
                mode = Some(match value.trim() {
                    "box" => Mode::Box,
                    "equal" => Mode::Equal,
                    "478" | "four-seven-eight" => Mode::FourSevenEight,
                    _ => return None,
                });
            }
            "seconds" => {
                seconds = value.trim().parse().ok()?;
            }
            "cycles" => {
                cycles = value.trim().parse().ok()?;
            }
            _ => {}
        }
    }

    Some(MenuSelection {
        mode: mode?,
        cycles: cycles.max(1),
        seconds: seconds.max(1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_box() {
        let original = MenuSelection {
            mode: Mode::Box,
            seconds: 6,
            cycles: 5,
        };
        let text = serialize(&original);
        let loaded = parse(&text).unwrap();
        assert_eq!(loaded.mode, Mode::Box);
        assert_eq!(loaded.seconds, 6);
        assert_eq!(loaded.cycles, 5);
    }

    #[test]
    fn roundtrip_four_seven_eight() {
        let original = MenuSelection {
            mode: Mode::FourSevenEight,
            seconds: 4,
            cycles: 3,
        };
        let text = serialize(&original);
        let loaded = parse(&text).unwrap();
        assert_eq!(loaded.mode, Mode::FourSevenEight);
        assert_eq!(loaded.cycles, 3);
    }

    #[test]
    fn parse_rejects_unknown_mode() {
        assert!(parse("mode=unknown\ncycles=1\n").is_none());
    }

    #[test]
    fn parse_rejects_missing_mode() {
        assert!(parse("seconds=4\ncycles=1\n").is_none());
    }
}
