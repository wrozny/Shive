//! Languages of the interface. They do not affect agents, who follow the conversation.
//!
//! A new language needs `lang/<code>/LC_MESSAGES/shive.po` and a line in [`LANGUAGES`].

/// Code and name, as its speakers write it. English is the language of the source.
pub const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("pl", "Polski")];

/// Switches the interface at once. `None` follows `SHIVE_LANG` or else Windows, and falls
/// back to English when there is no translation.
pub fn apply(chosen: Option<&str>) {
    let wanted = match chosen {
        Some(code) => code.to_owned(),
        None => std::env::var("SHIVE_LANG").ok().or_else(sys_locale::get_locale).unwrap_or_default(),
    };
    let primary = wanted.split(['-', '_']).next().unwrap_or_default().to_lowercase();
    let code = LANGUAGES.iter().map(|(code, _)| *code).find(|code| *code == primary).unwrap_or("en");
    let _ = slint::select_bundled_translation(code);
}
