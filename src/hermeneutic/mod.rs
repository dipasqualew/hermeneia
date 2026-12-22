//! Hermeneutics: the interpretive systems that narrations are compiled under.

pub mod model;
pub mod registry;

pub use model::{Hermeneutic, InvalidHermeneutic, Pattern, PatternArg, PredicateSig, Rule};
pub use registry::UnknownHermeneutic;
