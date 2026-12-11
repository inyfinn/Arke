//! Drive colors (Polish patch, 11.12.2026): each drive letter has a color, on the tabs on top and,
//! if chosen, on the folder icons in the list, so tabs and panes on different drives read apart.
//! A letter has a steady color of its own until one is picked for it in Settings › Appearance.

use std::path::Path;

use gpui::{App, Hsla};

use crate::settings::{DriveColors, Settings, SettingsStore};

/// The colors offered for a drive in Settings (RGB).
pub(crate) const PRESETS: [u32; 8] = [
    0xE8_A3_3D, 0xE2_5C_5C, 0x4F_9D_E8, 0x4C_BF_7A, 0xA8_7B_E8, 0x3E_C6_C6, 0xE8_7B_C4, 0x9A_A5_B1,
];

/// The letter a path is known by: its drive's (`X:\...`), or a share's server's first one.
pub(crate) fn mark(path: &Path) -> Option<char> {
    let text = path.to_str()?;
    let mut chars = text.chars();
    let first = chars.next()?;
    if first.is_ascii_alphabetic() && chars.next() == Some(':') {
        return Some(first.to_ascii_uppercase());
    }
    text.strip_prefix(r"\\")
        .and_then(|rest| rest.chars().next())
        .map(|c| c.to_ascii_uppercase())
}

/// The letter's own color: hues spread by the golden angle, so neighbouring letters differ.
pub(crate) fn auto_color(letter: char) -> Hsla {
    let n = f32::from(u8::try_from(letter).unwrap_or(b'A').saturating_sub(b'A'));
    gpui::hsla((n * 0.381_966).fract(), 0.65, 0.62, 1.)
}

/// The color picked for the letter, or its own.
pub(crate) fn color(letter: char, s: &Settings) -> Hsla {
    s.drive_color_overrides
        .get(&letter.to_string())
        .map_or_else(|| auto_color(letter), |&rgb| gpui::rgb(rgb).into())
}

/// A tab's color, unless drive colors are off.
pub(crate) fn tab_tint(path: Option<&Path>, cx: &mut App) -> Option<Hsla> {
    let s = &SettingsStore::global(cx).read(cx).settings;
    if s.drive_colors == DriveColors::Off {
        return None;
    }
    path.and_then(mark).map(|l| color(l, s))
}

/// The folder icons' color in a pane showing `path`, when they are colored too.
pub(crate) fn folder_tint(path: Option<&Path>, cx: &mut App) -> Option<Hsla> {
    let s = &SettingsStore::global(cx).read(cx).settings;
    if s.drive_colors != DriveColors::TabsAndFolders {
        return None;
    }
    path.and_then(mark).map(|l| color(l, s))
}

/// The drive letters present now.
pub(crate) fn letters() -> Vec<char> {
    #[cfg(windows)]
    {
        // SAFETY: no arguments; returns a bit mask.
        let mask = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mask & (1 << i) != 0)
            .map(|i| char::from(b'A' + i))
            .collect()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks() {
        assert_eq!(mark(Path::new(r"x:\Marketing")), Some('X'));
        assert_eq!(mark(Path::new(r"\\nas\share")), Some('N'));
        assert_eq!(mark(Path::new("relative")), None);
        assert_ne!(auto_color('C'), auto_color('D'));
    }
}
