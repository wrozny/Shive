//! Languages of the interface. They do not affect agents, who follow the conversation.
//!
//! A new language needs `lang/<code>/LC_MESSAGES/shive.po` and a line in [`LANGUAGES`].

/// Code and name, as its speakers write it. English is the language of the source.
pub const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("pl", "Polski")];

/// The language to start with: the one of Windows, or English when there is no translation.
/// Tests replace the language of Windows with `SHIVE_LANG`.
pub fn of_windows() -> &'static str {
    let locale = std::env::var("SHIVE_LANG").ok().or_else(sys_locale::get_locale).unwrap_or_default();
    let primary = locale.split(['-', '_']).next().unwrap_or_default().to_lowercase();
    LANGUAGES.iter().map(|(code, _)| *code).find(|code| *code == primary).unwrap_or("en")
}

/// Switches the interface at once. An unknown code comes from a newer Shive and changes nothing.
pub fn apply(code: &str) {
    let _ = slint::select_bundled_translation(code);
}
