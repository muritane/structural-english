//! Load and validate a runtime language configuration.
use crate::{grammar::Rule, lexicon::{Entry, WordClass}, morphology::{Case, Number, Person, PronounFeatures, ReferenceRule}};
use serde::Deserialize;
use std::{collections::{BTreeMap, BTreeSet}, fs, path::Path, sync::OnceLock};

pub const DEFAULT_PATH: &str = "config/english.toml";
pub const BUNDLED: &str = include_str!("../config/english.toml");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    schema: u32,
    #[serde(default)] words: Vec<WordGroup>,
    #[serde(default)] pronouns: Vec<PronounGroup>,
    #[serde(default)] rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WordGroup {
    forms: String,
    classes: Vec<WordClass>,
    #[serde(default)] base_verb: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PronounGroup {
    forms: String,
    person: Person,
    numbers: Vec<Number>,
    cases: Vec<Case>,
    reference: ReferenceRule,
}

#[derive(Debug)]
pub struct Model {
    entries: BTreeMap<String, Entry>,
    rules: Vec<Rule>,
}

fn forms(text: &str) -> Result<Vec<String>, String> {
    let words: Vec<_> = text.split_whitespace().map(str::to_ascii_lowercase).collect();
    if words.is_empty() || words.iter().any(|w| !w.bytes().all(|b| b.is_ascii_alphabetic())) {
        return Err(format!("Expected one or more ASCII word forms, found {text:?}"));
    }
    Ok(words)
}

fn add_class(entry: &mut Entry, class: WordClass) {
    if !entry.classes.contains(&class) { entry.classes.push(class); }
}

impl Model {
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let config: Config = toml::from_str(source).map_err(|e| e.to_string())?;
        if config.schema != 1 { return Err(format!("Unsupported schema {}", config.schema)); }
        let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
        for group in config.pronouns {
            if group.numbers.is_empty() || group.cases.is_empty() {
                return Err(format!("Pronoun group {:?} needs number and case candidates", group.forms));
            }
            let features = PronounFeatures {
                person: group.person, numbers: group.numbers, cases: group.cases, reference: group.reference,
            };
            for form in forms(&group.forms)? {
                let entry = entries.entry(form.clone()).or_default();
                if entry.pronoun.is_some() {
                    return Err(format!("Duplicate pronoun definition: {form}"));
                }
                add_class(entry, WordClass::PersonalPronoun);
                entry.pronoun = Some(features.clone());
            }
        }
        for group in config.words {
            if group.classes.is_empty() || group.classes.contains(&WordClass::PersonalPronoun) {
                return Err(format!("Use pronouns for personal-pronoun features; invalid classes for {:?}", group.forms));
            }
            if group.base_verb && !group.classes.contains(&WordClass::Verb) {
                return Err(format!("base_verb requires Verb in {:?}", group.forms));
            }
            for form in forms(&group.forms)? {
                let entry = entries.entry(form).or_default();
                for &class in &group.classes { add_class(entry, class); }
                entry.base_verb |= group.base_verb;
            }
        }
        let mut names = BTreeSet::new();
        for rule in &config.rules {
            if rule.name.trim().is_empty() || !names.insert(&rule.name) {
                return Err(format!("Empty or duplicate rule name: {:?}", rule.name));
            }
            if !matches!(rule.terminator, '.' | '?' | '!') || rule.slots.is_empty() {
                return Err(format!("Invalid terminator or empty slots in rule {}", rule.name));
            }
        }
        Ok(Self { entries, rules: config.rules })
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let data = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_toml(&data).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn lookup(&self, form: &str) -> Option<&Entry> {
        self.entries.get(&form.to_ascii_lowercase())
    }

    pub fn rules(&self) -> &[Rule] { &self.rules }
    pub fn word_count(&self) -> usize { self.entries.len() }

    /// The immutable bundled snapshot is useful for library callers and tests.
    /// CLI and GUI explicitly load a runtime configuration from disk.
    pub fn bundled() -> &'static Self {
        static MODEL: OnceLock<Model> = OnceLock::new();
        MODEL.get_or_init(|| Self::from_toml(BUNDLED).expect("bundled configuration is valid"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WordClass::*;
    #[test]
    fn bundled_inventory_retains_candidates() {
        let model = Model::bundled();
        assert_eq!(model.lookup("can").unwrap().classes, [ModalAuxiliary, Noun, Verb]);
        assert_eq!(model.lookup("her").unwrap().classes, [PersonalPronoun, Determiner]);
        assert_eq!(model.lookup("I").unwrap().pronoun.as_ref().unwrap().cases, [Case::Subject]);
        assert!(model.lookup("cann").is_none());
    }
    #[test]
    fn rejects_invalid_data() {
        for data in [
            "schema = 2",
            "schema = 1\n[[words]]\nforms = 'x'\nclasses = ['Noun']\nbase_verb = true",
            "schema = 1\n[[words]]\nforms = 'x!'\nclasses = ['Noun']",
            "schema = 1\n[[rules]]\nname = 'bad'\nterminator = '.'\nslots = ['Missing']",
            "schema = 1\nunknown = 2",
        ] { assert!(Model::from_toml(data).is_err(), "{data}"); }
    }
}
