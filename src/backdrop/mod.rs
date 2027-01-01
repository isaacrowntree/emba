//! A person in front of a backdrop: what every look stands on. Nothing here has a taste: it finds whose each
//! pixel is, cleans the backdrop, measures skin and checks the finished edges. How the light, the skin and the
//! colours should come out is the look's own ([`crate::rawdev::glossy`] is one).

pub mod check;
pub mod close;
pub mod crisp;
pub mod map;
pub mod matte;
pub mod moving;
pub mod set;
pub mod skin;

pub(crate) use {check::*, close::*, map::*, matte::*, moving::*, set::*, skin::*};
