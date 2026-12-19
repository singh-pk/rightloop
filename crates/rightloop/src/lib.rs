//! Rightloop, a library for AI apps that act on outside data.
//!
//! Every public item of the module crates is re-exported here, so an app depends on this crate
//! alone.
//!
//! ```
//! use rightloop::{Seq, SubjectId};
//!
//! assert!(SubjectId::new(String::from("conversation-17")).is_ok());
//! assert_eq!(Seq::zero().value(), 0);
//! ```

pub use rightloop_core::*;
