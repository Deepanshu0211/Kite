//! Alias validation is shared across launcher frontends.
use super::Chord;
use std::{collections::BTreeMap, sync::Arc};

pub type Bindings = BTreeMap<String, Arc<Binding>>;

#[derive(Debug, PartialEq, Eq)]
pub struct Binding {
    pub aliases: Vec<String>,
    pub(crate) letters: u64,
    pub chord: Option<Chord>,
    pub label: String,
}

impl Binding {
    pub fn parse(raw: &str, chord: Option<Chord>) -> Result<Self, &'static str> {
        let mut aliases = Vec::new();
        for word in raw
            .split(',')
            .map(str::trim)
            .filter(|word| !word.is_empty())
        {
            let alias = word.to_lowercase();
            if alias.chars().count() > 40 || alias.chars().any(char::is_control) {
                return Err("Keep each alias to 40 characters on one line");
            }
            if !alias.chars().any(char::is_alphabetic) || alias.contains(['/', '\\', ':']) {
                return Err("Include a letter and leave out paths and URLs");
            }
            if !aliases.contains(&alias) {
                if aliases.len() >= 8 {
                    return Err("Use up to eight aliases per item");
                }
                aliases.push(alias);
            }
        }
        let label = chord
            .map(|c| c.to_string())
            .unwrap_or_else(|| aliases.first().cloned().unwrap_or_default());
        Ok(Self {
            letters: aliases.iter().fold(0, |m, a| m | crate::search::letters(a)),
            aliases,
            chord,
            label,
        })
    }

    pub fn empty(&self) -> bool {
        self.chord.is_none() && self.aliases.is_empty()
    }

    pub fn conflict<'a>(&self, others: &'a Bindings, target: &str) -> Option<&'a str> {
        others
            .iter()
            .find(|(t, b)| {
                t.as_str() != target
                    && ((self.chord.is_some() && self.chord == b.chord)
                        || self.aliases.iter().any(|a| b.aliases.contains(a)))
            })
            .map(|(t, _)| t.as_str())
    }
}
