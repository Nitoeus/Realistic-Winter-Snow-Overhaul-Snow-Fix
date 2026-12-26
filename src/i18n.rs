//! Interface texts and language selection.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    En,
    Tr,
}

impl Language {
    pub const ALL: [Self; 2] = [Self::En, Self::Tr];

    /// System language when it is supported, otherwise English.
    pub fn detect() -> Self {
        Self::from_locale(&sys_locale::get_locale().unwrap_or_default())
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Tr => "Türkçe",
        }
    }

    fn from_locale(locale: &str) -> Self {
        match locale.split(['-', '_']).next() {
            Some("tr") => Self::Tr,
            _ => Self::En,
        }
    }

    fn source(self) -> &'static str {
        match self {
            Self::En => include_str!("../locales/en.json"),
            Self::Tr => include_str!("../locales/tr.json"),
        }
    }
}

pub struct Texts {
    entries: HashMap<String, String>,
}

impl Texts {
    pub fn load(language: Language) -> Self {
        let entries =
            serde_json::from_str(language.source()).expect("embedded locale is valid JSON");
        Self { entries }
    }

    /// Falls back to the key itself so a missing text is visible but harmless.
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str {
        self.entries.get(key).map_or(key, String::as_str)
    }

    /// For keys built at run time, which cannot be handed back as a fallback.
    pub fn get_or_empty(&self, key: &str) -> &str {
        self.entries.get(key).map_or("", String::as_str)
    }

    pub fn format(&self, key: &str, values: &[(&str, &str)]) -> String {
        values
            .iter()
            .fold(self.get(key).to_owned(), |text, (name, value)| {
                text.replace(&format!("{{{name}}}"), value)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_locales_use_english() {
        assert_eq!(Language::from_locale("tr-TR"), Language::Tr);
        assert_eq!(Language::from_locale("de-DE"), Language::En);
        assert_eq!(Language::from_locale(""), Language::En);
    }

    #[test]
    fn every_language_has_the_same_texts_and_placeholders() {
        let placeholders = |text: &str| {
            let mut names: Vec<_> = text
                .split('{')
                .skip(1)
                .filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_owned()))
                .collect();
            names.sort();
            names
        };
        let english = Texts::load(Language::En).entries;
        for language in Language::ALL {
            let other = Texts::load(language).entries;
            assert_eq!(english.len(), other.len());
            for (key, text) in &english {
                assert_eq!(placeholders(text), placeholders(&other[key]), "{key}");
            }
        }
    }
}
