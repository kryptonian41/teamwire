//! `teamwire evidence`: the user's own copy of the model evidence, at
//! `$TEAMWIRE_HOME/evidence/`, and the steps that read, check, fetch and
//! replace it (ADR 0067). `teamwire models --for` reads the evidence
//! through `store::load`, so the user's copy wins wherever evidence is shown.
//!
//! Never: fall back without a word to the compiled-in copy when the user's
//! copy is broken, or replace the user's copy without a zip backup first.

pub(crate) mod store;
