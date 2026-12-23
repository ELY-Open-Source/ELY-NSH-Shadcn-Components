//! The ten themes, switched by `set_tokens` without rebuilding the tree; light/dark follow the system.

use nsh_core::{element::Tokens, prelude::*};

use crate::themes::THEMES;

/// The design tokens of theme `id`; errs on an unknown id or an unreadable theme file.
pub fn tokens(id: &str) -> Result<Tokens, String> {
    let file = THEMES
        .iter()
        .find(|file| file.id == id)
        .ok_or_else(|| format!("unknown theme `{id}`"))?;
    let theme = nsh_base::Theme::from_json(file.json).map_err(|e| format!("theme `{id}`: {e}"))?;
    Ok(theme.into_tokens())
}

/// Switches to theme `id`, restyling without rebuilding the tree; keeps light/dark.
pub fn apply(id: &str) -> Result<(), String> {
    let tokens = tokens(id)?;
    crate::motion::restyle(|| set_tokens(tokens));
    log::info!(target: "ely::theme", "theme {id}");
    Ok(())
}

/// A theme: its id, English and Chinese names.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ThemeInfo {
    /// The id `Themes.set` takes.
    pub id: SharedString,
    /// The English name.
    pub name: SharedString,
    /// The Chinese name.
    pub zh: SharedString,
}

/// The themes.
#[module]
pub struct Themes;

#[module]
impl Themes {
    /// Switches to theme `id`, restyling the app without rebuilding it.
    pub async fn set(id: String) -> Result<(), String> {
        apply(&id)
    }

    /// The themes, in order.
    pub fn list() -> Vec<ThemeInfo> {
        THEMES
            .iter()
            .map(|file| ThemeInfo {
                id: file.id.into(),
                name: file.name.into(),
                zh: file.zh.into(),
            })
            .collect()
    }
}
