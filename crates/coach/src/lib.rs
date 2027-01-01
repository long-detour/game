//! Coachwork: how the parts of a car are cut out of its body, and how they're held.
//!
//! A body is one smooth surface, so that the light runs over it unbroken. A part is an [`Outline`]
//! on it. [`cut`] makes sheet metal of that: its edge is folded over, and it has an inner side. What
//! stays of the body is cut with the same outline, a gap further out, so the two always fit.
//!
//! All in the car's own frame, in metres: right = +X, up = +Y, forward = -Z.

mod hinge;
mod outline;
mod sheet;

pub use hinge::{Hinge, Swing};
pub use outline::Outline;
pub use sheet::{Fold, Sheet, cut};
