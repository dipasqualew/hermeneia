//! Looks up hermeneutics that have a short name on the command line.
//!
//! They are ordinary modules from `library/`, embedded so that the names work in any directory.

use std::fmt;

use super::model::Hermeneutic;
use crate::modules::Library;

/// The embedded modules, by name.
const MODULES: &[(&str, &str)] = &[
    (
        "Readings.Orpheus",
        include_str!("../../library/Readings.Orpheus.hn"),
    ),
    (
        "Stories.BackwardGlance",
        include_str!("../../library/Stories.BackwardGlance.hn"),
    ),
];

/// The IDs of the built-in hermeneutics.
pub const IDS: &[&str] = &["orpheus"];

/// No built-in hermeneutic has the requested ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownHermeneutic {
    pub id: String,
}

impl fmt::Display for UnknownHermeneutic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unknown hermeneutic `{}` (known: {})",
            self.id,
            IDS.join(", ")
        )
    }
}

impl std::error::Error for UnknownHermeneutic {}

/// Loads the built-in hermeneutic called `id`.
///
/// # Errors
///
/// Returns [`UnknownHermeneutic`] if there is no built-in with that ID.
///
/// # Panics
///
/// Panics if an embedded module does not load. That is a bug in the compiler, not in
/// the user's input.
pub fn get(id: &str) -> Result<Hermeneutic, UnknownHermeneutic> {
    let entry = match id {
        "orpheus" => "Readings.Orpheus",
        _ => return Err(UnknownHermeneutic { id: id.to_owned() }),
    };
    let text = embedded(entry).expect("every alias has an embedded module");
    let hermeneutic =
        Library::from_source(entry, text, |name| embedded(name).map(ToOwned::to_owned))
            .map_err(|mut errors| errors.remove(0))
            .and_then(|library| library.reading());
    match hermeneutic {
        Ok(hermeneutic) => Ok(hermeneutic),
        Err(error) => panic!(
            "built-in hermeneutic `{id}` is invalid: {}: {}",
            error.location.module, error.message
        ),
    }
}

fn embedded(name: &str) -> std::io::Result<&'static str> {
    MODULES
        .iter()
        .find(|(module, _)| *module == name)
        .map(|(_, text)| *text)
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_orpheus() {
        let orpheus = get("orpheus").unwrap();
        assert_eq!(orpheus.id, "orpheus");
        assert_eq!(orpheus.version, "1");
        let rules: Vec<_> = orpheus.rules.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(rules, ["return_condition"]);
        assert_eq!(orpheus.rules[0].kind, "narrative_consequence");
        assert_eq!(orpheus.validate(), Ok(()));
    }

    #[test]
    fn orpheus_keeps_its_vocabulary() {
        let orpheus = get("orpheus").unwrap();
        let signatures: Vec<_> = orpheus
            .predicates
            .iter()
            .map(|p| (p.name.as_str(), p.arity, p.roles.join(", ")))
            .collect();
        assert_eq!(
            signatures,
            [
                (
                    "looks_back_before_daylight",
                    2,
                    "rescuer, rescued".to_owned()
                ),
                ("loses_again", 2, "rescuer, rescued".to_owned()),
                ("universal_claim", 1, "text".to_owned()),
            ]
        );
        assert!(orpheus.predicates.iter().all(|p| !p.gloss.is_empty()));
        assert_ne!(orpheus.description, "");
    }

    #[test]
    fn every_listed_id_loads() {
        for id in IDS {
            assert_eq!(get(id).unwrap().id, *id);
        }
    }

    #[test]
    fn any_other_id_is_unknown() {
        for id in ["", "Orpheus", "orpheus ", "freud"] {
            let error = get(id).unwrap_err();
            assert_eq!(error.id, id);
            assert_eq!(
                error.to_string(),
                format!("unknown hermeneutic `{id}` (known: orpheus)")
            );
        }
    }
}
