//! The Loom contract's stand-in: the `ThreadName` a thread is known by,
//! declared in Logos and generated whole. The generated file is the
//! `library` namespace; its items are exposed at this crate's root.

#[path = "generated/library.rs"]
mod library;

pub use library::*;
