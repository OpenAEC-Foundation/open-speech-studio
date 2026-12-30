//! AEC spelling and Dutch pronunciation rules. Spoken aliases never replace the
//! source document: they are applied only to the text sent to the TTS engine.
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Term {
    pub canonical: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub pronunciation_nl: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_pronunciation_nl: Option<String>,
    #[serde(default)]
    pub case_sensitive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Change {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreparedText {
    pub text: String,
    pub changes: Vec<Change>,
}

pub fn default_terms() -> Vec<Term> {
    serde_json::from_str(include_str!("../../../resources/aec-terminology.json"))
        .expect("bundled terminology must be valid JSON")
}

pub fn normalize(text: &str) -> PreparedText {
    transform(text, false, &HashMap::new())
}

pub fn prepare_speech(
    text: &str,
    language: &str,
    overrides: &HashMap<String, String>,
) -> PreparedText {
    if !language.to_lowercase().starts_with("nl") {
        return PreparedText {
            text: text.to_owned(),
            changes: vec![],
        };
    }
    transform(text, true, overrides)
}

fn transform(text: &str, speak: bool, overrides: &HashMap<String, String>) -> PreparedText {
    let mut terms = default_terms();
    if speak {
        let mut custom: Vec<_> = overrides.iter().collect();
        custom.sort_by_key(|(word, _)| *word);
        for (word, spoken) in custom {
            if word.trim().is_empty() || spoken.trim().is_empty() {
                continue;
            }
            if let Some(term) = terms
                .iter_mut()
                .find(|t| t.canonical.eq_ignore_ascii_case(word))
            {
                term.pronunciation_nl = spoken.clone();
            } else {
                terms.push(Term {
                    canonical: word.clone(),
                    aliases: vec![],
                    pronunciation_nl: spoken.clone(),
                    display_pronunciation_nl: None,
                    case_sensitive: word.chars().count() <= 2,
                });
            }
        }
    }
    // Longest aliases win, e.g. Open A E C before the individual A E C alias.
    let mut alternatives = Vec::new();
    for (i, term) in terms.iter().enumerate() {
        let canonical = regex::escape(&term.canonical);
        alternatives.push((
            term.canonical.len(),
            format!(
                "(?P<c{i}>\\b{}\\b)",
                if term.case_sensitive {
                    canonical
                } else {
                    format!("(?i:{canonical})")
                }
            ),
        ));
        for (j, alias) in term.aliases.iter().enumerate() {
            let pattern = alias
                .split_whitespace()
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join(r"\s+");
            alternatives.push((alias.len(), format!(r"(?P<a{i}_{j}>\b(?i:{pattern})\b)")));
        }
    }
    alternatives.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let regex = Regex::new(
        &alternatives
            .into_iter()
            .map(|(_, p)| p)
            .collect::<Vec<_>>()
            .join("|"),
    )
    .expect("escaped terminology patterns");
    let mut changes = Vec::new();
    let result = regex
        .replace_all(text, |caps: &Captures| {
            let term = terms
                .iter()
                .enumerate()
                .find_map(|(i, term)| {
                    (caps.name(&format!("c{i}")).is_some()
                        || term
                            .aliases
                            .iter()
                            .enumerate()
                            .any(|(j, _)| caps.name(&format!("a{i}_{j}")).is_some()))
                    .then_some(term)
                })
                .expect("every match has a term");
            let replacement = if speak {
                &term.pronunciation_nl
            } else {
                &term.canonical
            };
            let original = caps.get(0).unwrap().as_str();
            if original != replacement {
                changes.push(Change {
                    from: original.to_owned(),
                    to: replacement.clone(),
                });
            }
            replacement.clone()
        })
        .into_owned();
    PreparedText {
        text: result,
        changes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonicalizes_dutch_brand_variants_without_touching_ordinary_it_or_substrings() {
        assert_eq!(
            normalize("OpenAC en Open A E C met Revit en Alplan, i tee en IFC.").text,
            "OpenAEC en OpenAEC met Revit en Allplan, IT en IFC."
        );
        let ordinary =
            "it is open access; een cadeau, positIE, éOpenAC en ITer. OpenAI blijft OpenAI.";
        assert_eq!(normalize(ordinary).text, ordinary);
    }
    #[test]
    fn uses_confirmed_dutch_spelling_sounds_without_changing_written_text() {
        let written = "OpenAEC, IT, Revit, Allplan, IFC en BIM. it blijft it.";
        let spoken = prepare_speech(written, "nl_NL", &HashMap::new());
        assert_eq!(
            spoken.text,
            "open aa ee see, ie tee, revvit, al plan, ie ef see en bim. it blijft it."
        );
        assert_eq!(
            prepare_speech(written, "en_US", &HashMap::new()).text,
            written
        );
        assert!(!spoken.changes.is_empty());
    }
    #[test]
    fn custom_pronunciations_are_literal_and_applied_once() {
        let custom = HashMap::from([
            ("OpenAEC".into(), "IT $5".into()),
            ("Project.X".into(), "project iks".into()),
        ]);
        assert_eq!(
            prepare_speech("OpenAEC Project.X ProjectaX", "nl", &custom).text,
            "IT $5 project iks ProjectaX"
        );
    }
}
