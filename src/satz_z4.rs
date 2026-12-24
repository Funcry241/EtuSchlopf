//! Geometry and label validation before native vector output.
use super::vertrag::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "satz_z4_bind.rs"]
mod bind;
pub use bind::*;
#[path = "satz_z4_validate.rs"]
mod validate;

fn invalid(msg: impl Into<String>) -> Stop {
    Stop::Invalid(msg.into())
}
