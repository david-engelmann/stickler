//! Stickler reviews unified diffs against six built in Python smell rules,
//! separates borderline candidates for LLM verdict arbitration, and renders
//! deterministic readings over recorded change sets and collections.
//!
//! All loaders, checks, seat readers, readings, and renderers stand as pure
//! functions in this library. Nothing in the crate writes to inspected files
//! or opens a network socket. The command line binary in `cli` is a thin
//! dispatch shell over these modules.
//!
//! # Checking a diff
//!
//! [`checker::check_diff_text`] reads a unified diff as text and returns
//! one [`checker::Objection`] for each of the six built in rules that
//! matched an added line. The function does not write files or call a
//! model.
//!
//! ```
//! use stickler::checker::check_diff_text;
//!
//! let diff = "\
//! --- a/orders.py
//! +++ b/orders.py
//! @@ -4,5 +4,7 @@
//!      try:
//!          total = sum(order.lines)
//! +    except:
//! +        print(total)
//!      return total
//! ";
//! let objections = check_diff_text(diff);
//! assert_eq!(objections.len(), 2);
//! assert_eq!(objections[0].category, "smell");
//! assert_eq!(objections[1].category, "smell");
//! ```
//!
//! # Readings
//!
//! The command line's twenty one commands sit in [`cli`]. Loaders and
//! readings for change sets and collections live in the modules named
//! after those commands, for example [`census`], [`contested`],
//! [`split`], and [`rejudged`]. [`review`] validates a review object
//! and decides its verdict. [`render`] turns reviews and readings into
//! the plain text the binary prints.

pub mod borderline;
pub mod categories;
pub mod census;
pub mod changeset;
pub mod checker;
pub mod choices;
pub mod cli;
pub mod contested;
pub mod files;
pub mod flags;
pub mod grounds;
pub mod json;
pub mod judgements;
pub mod models;
pub mod outcomes;
pub mod pattern;
pub mod pycompat;
pub mod rejudged;
pub mod render;
pub mod review;
pub mod scan;
pub mod sets;
pub mod shapes;
pub mod split;
pub mod standings;
pub mod states;
pub mod verdicts;
pub mod verdicts_reading;
