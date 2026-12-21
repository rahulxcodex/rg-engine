//! Fixed-step collision, character motion and optional rigid-body dynamics.
//! All public geometry uses meters and right-handed, Y-up coordinates.
mod character;
mod cloth;
#[cfg(feature = "dynamics")]
mod dynamics;
mod query_scene;
mod sensors;

pub use character::*;
pub use cloth::*;
#[cfg(feature = "dynamics")]
pub use dynamics::*;
pub use query_scene::*;
pub use sensors::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PhysicsError {
    #[error("invalid or non-finite physics input")]
    InvalidInput,
    #[error("operation requires a supported convex shape")]
    UnsupportedShape,
    #[error("collider {0:?} already exists")]
    DuplicateCollider(ColliderKey),
    #[error("collider {0:?} does not exist")]
    MissingCollider(ColliderKey),
    #[error("unable to find a legal pose near collider {0:?}")]
    Blocked(ColliderKey),
}
