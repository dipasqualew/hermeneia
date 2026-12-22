//! Looks up built-in hermeneutics by ID.

use std::fmt;

use super::builtin::orpheus::orpheus_v1;
use super::model::Hermeneutic;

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
/// Panics if the built-in fails [`Hermeneutic::validate`]. That is a bug in the compiler, not in
/// the user's input.
pub fn get(id: &str) -> Result<Hermeneutic, UnknownHermeneutic> {
    let hermeneutic = match id {
        "orpheus" => orpheus_v1(),
        _ => return Err(UnknownHermeneutic { id: id.to_owned() }),
    };
    if let Err(error) = hermeneutic.validate() {
        panic!("built-in hermeneutic `{id}` is invalid: {error}");
    }
    Ok(hermeneutic)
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
