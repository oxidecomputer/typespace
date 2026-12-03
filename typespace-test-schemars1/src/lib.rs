// Copyright 2026 Oxide Computer Company

//! Checks generated schemars 1.x output against a real schemars 1.x.
//!
//! Generated code names its schemars dependency `::schemars`, and a
//! crate resolves that name to one version, so output written for
//! schemars 1.x cannot compile inside the main test crate, whose
//! `schemars` is 0.8. This crate's tests render with
//! `TypespaceTrait::JsonSchema`, bring schemars 1.x into scope as
//! `schemars`, and both compile the output and assert the schemas it
//! produces.
