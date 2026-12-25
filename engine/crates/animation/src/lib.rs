//! Skeleton preparation, pose selection, 2D blend spaces, analytical two-bone IK,
//! skinning palettes, and marker recovery for RG Engine (`docs/logic/05-animation.md`).

#![forbid(unsafe_code)]

pub mod ik;
pub mod markers;
pub mod pose;
pub mod rig;

/// Errors returned by animation preparation, evaluation, and IK solving.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AnimationError {
    /// Invalid skeleton topology, missing bone, or bad parameter.
    #[error("invalid animation data: {0}")]
    Invalid(&'static str),
    /// Cycle detected in parent links.
    #[error("skeleton parent cycle at bone '{0}'")]
    Cycle(String),
    /// Missing required semantic bone or socket.
    #[error("missing required bone or socket: {0}")]
    Missing(String),
    /// Singular bind or inverse-bind transform.
    #[error("singular bind transform on bone '{0}'")]
    SingularBind(String),
    /// Grip target cannot be reached within rig limb limits.
    #[error("unreachable grip target '{0}'")]
    UnreachableGrip(String),
}
