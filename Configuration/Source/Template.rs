//! # Template: Vine's crate-specific lexemes
//!
//! ## What this is
//!
//! The local `V!` lexicon for Vine's notification parameters. A Vine
//! notification arrives with camelCase and legacy snake_case aliases for the
//! same field; these shapes name that alias motion once.
//!
//! ## Why it exists
//!
//! The extension host sends `groupHandle` while older senders sent
//! `group_handle`, and the same pair exists for handles, provider IDs and
//! group IDs. The shared `Factory::T!` lexicon owns the generic extraction
//! shapes; Vine owns the alias-key shapes because no other Element carries
//! that motion.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `V!` has only these arms.



