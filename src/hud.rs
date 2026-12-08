//! Place header and presence HUD.
///
/// The data rendered here is supplied by zscheme through the ephemeral UI
/// bridge; Operator never fetches or interprets room state itself.
use leptos::prelude::*;

use crate::config::OperatorConfig;
use crate::state::{AppState, PresenceEntry};

pub const HEADER_ENABLED_KEY: &str = ".my.config.header.enabled";
pub const PRESENCE_ENABLED_KEY: &str = ".my.config.presence.enabled";
pub const PRESENCE_PLACEMENT_KEY: &str = ".my.config.presence.placement";
pub const PRESENCE_NAME_FORMAT_KEY: &str = ".my.config.presence.name_format";
pub const EDITOR_PLACEMENT_KEY: &str = ".my.config.editor.placement";

/// A boolean config switch is enabled only by the trimmed, case-insensitive
/// value `true`.
pub fn config_enabled(config: &OperatorConfig, key: &str) -> bool {
    config
        .get(key)
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
}

/// Presence is shown only while focused and when its config switch is on.
pub fn presence_visible(config: &OperatorConfig, focused: bool) -> bool {
    focused && config_enabled(config, PRESENCE_ENABLED_KEY)
}

// ── Name formatting ────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameFormat {
    Nick,
    Name,
    NickName,
    NameNick,
}

impl NameFormat {
    pub fn from_config(config: &OperatorConfig) -> Self {
        match config
            .get(PRESENCE_NAME_FORMAT_KEY)
            .map(|value| value.trim().to_lowercase())
            .as_deref()
        {
            Some("name") => Self::Name,
            Some("nick-name" | "nick (name)") => Self::NickName,
            Some("name-nick" | "name (nick)") => Self::NameNick,
            _ => Self::Nick,
        }
    }

    /// Render one presence entry.
    ///
    /// Empty fields are dropped without parentheses; when both are empty the
    /// actor DID/DID-URL is shown. Equal non-empty fields are not repeated.
    pub fn format(self, entry: &PresenceEntry) -> String {
        let name = entry.name.trim();
        let nick = entry.nick.trim();

        if name.is_empty() && nick.is_empty() {
            return entry.actor.clone();
        }
        if name == nick {
            return nick.to_string();
        }

        match self {
            Self::Nick => {
                if nick.is_empty() {
                    name.to_string()
                } else {
                    nick.to_string()
                }
            }
            Self::Name => {
                if name.is_empty() {
                    nick.to_string()
                } else {
                    name.to_string()
                }
            }
            Self::NickName => {
                if nick.is_empty() {
                    name.to_string()
                } else if name.is_empty() {
                    nick.to_string()
                } else {
                    format!("{nick} ({name})")
                }
            }
            Self::NameNick => {
                if name.is_empty() {
                    nick.to_string()
                } else if nick.is_empty() {
                    name.to_string()
                } else {
                    format!("{name} ({nick})")
                }
            }
        }
    }
}

// ── Placement ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresencePlacement {
    Left,
    Right,
    Bottom,
}

impl PresencePlacement {
    pub fn from_config(config: &OperatorConfig) -> Self {
        match config
            .get(PRESENCE_PLACEMENT_KEY)
            .map(|value| value.trim().to_lowercase())
            .as_deref()
        {
            Some("left") => Self::Left,
            Some("bottom") => Self::Bottom,
            _ => Self::Right,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Bottom => "bottom",
        }
    }
}

/// Resolve the editor placement after accounting for a visible presence panel.
///
/// Presence wins its slot.  When the configured editor placement collides with
/// it, the editor moves to a free slot: `left` for a bottom presence,
/// `bottom` for a left or right presence.  Invalid configured values fall back
/// to `bottom`.
pub fn effective_editor_placement(
    configured: &str,
    presence_visible: bool,
    presence: PresencePlacement,
) -> &'static str {
    let resolved = match configured.trim().to_lowercase().as_str() {
        "left" => "left",
        "right" => "right",
        _ => "bottom",
    };

    if presence_visible && resolved == presence.as_str() {
        match presence {
            PresencePlacement::Bottom => "left",
            PresencePlacement::Left | PresencePlacement::Right => "bottom",
        }
    } else {
        resolved
    }
}

// ── Document title ─────────────────────────────────────────────────────────

fn set_document_title(title: &str) {
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            document.set_title(title);
        }
    }
}

/// Keep the browser tab title in step with the current place name.
#[component]
pub fn DocumentTitle(state: AppState) -> impl IntoView {
    Effect::new(move |_| {
        let focused = state.focus_actor.get().is_some();
        let title = match state.place_view.get() {
            Some(place) if focused && !place.name.trim().is_empty() => {
                place.name.trim().to_string()
            }
            _ => "operator".to_string(),
        };
        set_document_title(&title);
    });

    on_cleanup(|| set_document_title("operator"));
}

// ── Place header ───────────────────────────────────────────────────────────

/// Describe the focused place.  The place name is shown in the tab title, so
/// the header only carries the description.
#[component]
pub fn PlaceHeader(state: AppState, config: RwSignal<OperatorConfig>) -> impl IntoView {
    let visible = move || {
        if !config_enabled(&config.get(), HEADER_ENABLED_KEY) {
            return false;
        }
        if state.focus_actor.get().is_none() {
            return false;
        }
        state
            .place_view
            .get()
            .is_some_and(|place| !place.description.trim().is_empty())
    };

    view! {
        <Show when=visible>
            {move || {
                let description = state
                    .place_view
                    .get()
                    .map(|place| place.description)
                    .unwrap_or_default();
                view! {
                    <header class="place-header" role="status" aria-live="polite">
                        <p>{description}</p>
                    </header>
                }
            }}
        </Show>
    }
}

// ── Presence panel ─────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct PresenceRow {
    entry: PresenceEntry,
    display: String,
    alias: Option<String>,
}

fn build_rows(config: &OperatorConfig, entries: Vec<PresenceEntry>) -> Vec<PresenceRow> {
    let format = NameFormat::from_config(config);
    let mut rows: Vec<PresenceRow> = entries
        .into_iter()
        .map(|entry| {
            let alias = config
                .reverse_alias(&entry.actor)
                .map(|alias| format!("@{alias}"));
            let display = match &alias {
                Some(alias) => alias.strip_prefix('@').unwrap_or(alias).to_string(),
                None => format.format(&entry),
            };
            PresenceRow {
                entry,
                display,
                alias,
            }
        })
        .collect();
    rows.sort_by(|left, right| {
        left.display
            .to_lowercase()
            .cmp(&right.display.to_lowercase())
            .then_with(|| left.entry.actor.cmp(&right.entry.actor))
    });
    rows
}

/// Render zscheme's presence snapshot.  Entries are kept in the order supplied
/// by zscheme's authoritative children collection but sorted for display.
#[component]
pub fn PresencePanel(state: AppState, config: RwSignal<OperatorConfig>) -> impl IntoView {
    let visible = move || presence_visible(&config.get(), state.focus_actor.get().is_some());

    let presence_entries = state.presence_entries;
    let rows = RwSignal::new(build_rows(
        &config.get_untracked(),
        presence_entries.get_untracked(),
    ));

    // Keyed <For> reuses a row when its actor is unchanged, so each row also
    // reads this signal to pick up label and alias changes.
    Effect::new(move |_| {
        rows.set(build_rows(&config.get(), presence_entries.get()));
    });

    view! {
        <Show when=visible>
            <aside class="presence-panel">
                <ul class="presence-list">
                    <For
                        each=move || rows.get()
                        key=|row| row.entry.actor.clone()
                        children=move |row| {
                            let actor = row.entry.actor.clone();
                            let display = {
                                let fallback = row.display.clone();
                                let actor = actor.clone();
                                move || {
                                    rows.get()
                                        .into_iter()
                                        .find(|current| current.entry.actor == actor)
                                        .map_or_else(|| fallback.clone(), |current| current.display)
                                }
                            };
                            let alias = {
                                let actor = actor.clone();
                                move || {
                                    rows.get()
                                        .into_iter()
                                        .find(|current| current.entry.actor == actor)
                                        .and_then(|current| current.alias)
                                }
                            };
                            let known = move || {
                                alias().map(|tooltip| {
                                    view! {
                                        <span class="presence-known" title=tooltip>"@"</span>
                                    }
                                })
                            };
                            view! {
                                <li class="presence-entry" title=actor>
                                    <span class="presence-name">{known}{display}</span>
                                </li>
                            }
                        }
                    />
                </ul>
            </aside>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(actor: &str, name: &str, nick: &str) -> PresenceEntry {
        PresenceEntry {
            actor: actor.to_string(),
            name: name.to_string(),
            nick: nick.to_string(),
        }
    }

    fn config_with(key: &str, value: &str) -> OperatorConfig {
        let mut config = OperatorConfig::new();
        config.set(key, value);
        config
    }

    #[test]
    fn nick_format_shows_nick() {
        let config = config_with(PRESENCE_NAME_FORMAT_KEY, "nick");
        let format = NameFormat::from_config(&config);
        assert_eq!(
            format.format(&entry("did:ma:a", "Alice Smith", "alice")),
            "alice"
        );
    }

    #[test]
    fn name_format_shows_name() {
        let config = config_with(PRESENCE_NAME_FORMAT_KEY, "name");
        let format = NameFormat::from_config(&config);
        assert_eq!(
            format.format(&entry("did:ma:a", "Alice Smith", "alice")),
            "Alice Smith"
        );
    }

    #[test]
    fn nick_name_format_shows_both() {
        let config = config_with(PRESENCE_NAME_FORMAT_KEY, "nick-name");
        let format = NameFormat::from_config(&config);
        assert_eq!(
            format.format(&entry("did:ma:a", "Alice Smith", "alice")),
            "alice (Alice Smith)"
        );
    }

    #[test]
    fn name_nick_format_shows_both() {
        let config = config_with(PRESENCE_NAME_FORMAT_KEY, "name-nick");
        let format = NameFormat::from_config(&config);
        assert_eq!(
            format.format(&entry("did:ma:a", "Alice Smith", "alice")),
            "Alice Smith (alice)"
        );
    }

    #[test]
    fn human_name_format_forms_are_accepted() {
        let nick_name = config_with(PRESENCE_NAME_FORMAT_KEY, "nick (name)");
        assert_eq!(NameFormat::from_config(&nick_name), NameFormat::NickName);

        let name_nick = config_with(PRESENCE_NAME_FORMAT_KEY, "name (nick)");
        assert_eq!(NameFormat::from_config(&name_nick), NameFormat::NameNick);
    }

    #[test]
    fn unknown_name_format_falls_back_to_nick() {
        let config = config_with(PRESENCE_NAME_FORMAT_KEY, "fancy");
        assert_eq!(NameFormat::from_config(&config), NameFormat::Nick);
    }

    #[test]
    fn missing_fields_are_shown_without_parentheses() {
        let format = NameFormat::NickName;
        assert_eq!(format.format(&entry("did:ma:a", "", "alice")), "alice");
        assert_eq!(format.format(&entry("did:ma:a", "Alice", "")), "Alice");

        let format = NameFormat::NameNick;
        assert_eq!(format.format(&entry("did:ma:a", "", "alice")), "alice");
        assert_eq!(format.format(&entry("did:ma:a", "Alice", "")), "Alice");
    }

    #[test]
    fn equal_fields_are_not_repeated() {
        for format in [
            NameFormat::Nick,
            NameFormat::Name,
            NameFormat::NickName,
            NameFormat::NameNick,
        ] {
            assert_eq!(format.format(&entry("did:ma:a", "Alice", "Alice")), "Alice");
        }
    }

    #[test]
    fn both_empty_fields_fall_back_to_the_actor() {
        for format in [
            NameFormat::Nick,
            NameFormat::Name,
            NameFormat::NickName,
            NameFormat::NameNick,
        ] {
            assert_eq!(
                format.format(&entry("did:ma:a#room", "", "")),
                "did:ma:a#room"
            );
        }
    }

    #[test]
    fn alias_takes_precedence_over_name_and_nick() {
        let mut config = config_with(PRESENCE_NAME_FORMAT_KEY, "nick");
        config.set(".my.aliases.Andika", "did:ma:duckie");

        let rows = build_rows(
            &config,
            vec![entry("did:ma:duckie", "Donald Duck", "Duckie")],
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].display, "Andika");
        assert_eq!(rows[0].alias.as_deref(), Some("@Andika"));
    }

    #[test]
    fn base_did_alias_does_not_flag_a_fragment_actor() {
        let mut config = config_with(PRESENCE_NAME_FORMAT_KEY, "nick");
        config.set(".my.aliases.Andika", "did:ma:duckie");

        let rows = build_rows(
            &config,
            vec![entry("did:ma:duckie#workshop", "Donald Duck", "Duckie")],
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].display, "Duckie");
        assert_eq!(rows[0].alias, None);
    }

    #[test]
    fn exact_did_url_alias_flags_a_fragment_actor() {
        let mut config = config_with(PRESENCE_NAME_FORMAT_KEY, "nick");
        config.set(".my.aliases.Andika", "did:ma:duckie#workshop");

        let rows = build_rows(
            &config,
            vec![entry("did:ma:duckie#workshop", "Donald Duck", "Duckie")],
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].display, "Andika");
        assert_eq!(rows[0].alias.as_deref(), Some("@Andika"));
    }

    #[test]
    fn placement_parses_known_values_and_falls_back_to_right() {
        assert_eq!(
            PresencePlacement::from_config(&config_with(PRESENCE_PLACEMENT_KEY, "left")),
            PresencePlacement::Left
        );
        assert_eq!(
            PresencePlacement::from_config(&config_with(PRESENCE_PLACEMENT_KEY, "right")),
            PresencePlacement::Right
        );
        assert_eq!(
            PresencePlacement::from_config(&config_with(PRESENCE_PLACEMENT_KEY, "bottom")),
            PresencePlacement::Bottom
        );
        assert_eq!(
            PresencePlacement::from_config(&config_with(PRESENCE_PLACEMENT_KEY, "sideways")),
            PresencePlacement::Right
        );
    }

    #[test]
    fn invalid_editor_placement_falls_back_to_bottom() {
        assert_eq!(
            effective_editor_placement("sideways", false, PresencePlacement::Right),
            "bottom"
        );
    }

    #[test]
    fn visible_presence_wins_its_slot() {
        assert_eq!(
            effective_editor_placement("bottom", true, PresencePlacement::Bottom),
            "left"
        );
        assert_eq!(
            effective_editor_placement("left", true, PresencePlacement::Left),
            "bottom"
        );
        assert_eq!(
            effective_editor_placement("right", true, PresencePlacement::Right),
            "bottom"
        );
    }

    #[test]
    fn non_conflicting_editor_placement_is_kept() {
        assert_eq!(
            effective_editor_placement("left", true, PresencePlacement::Right),
            "left"
        );
        assert_eq!(
            effective_editor_placement("right", true, PresencePlacement::Bottom),
            "right"
        );
        assert_eq!(
            effective_editor_placement("bottom", false, PresencePlacement::Bottom),
            "bottom"
        );
    }
}
