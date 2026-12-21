//! Canonical RG Engine math primitives (right-handed, meters, `+Y` up, local forward `-Z`).
//!
//! Kept intentionally small and dependency-free so rendering/physics crates using `glam`
//! can implement trivial `From` conversions without forcing version lockstep.

use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// Errors produced when validating math inputs at subsystem boundaries (`docs/logic/12-infrastructure.md` §12.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericError {
    /// One or more components were `NaN` or infinite.
    NonFinite,
    /// Cannot normalize a vector or quaternion with near-zero length.
    ZeroLength,
    /// A divisor, radius, or dimension was non-positive or invalid.
    InvalidDimension,
}

/// 2D vector used for movement axes, screen coordinates, and safe-area layout.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    /// Horizontal component.
    pub x: f32,
    /// Vertical component.
    pub y: f32,
}

impl Vec2 {
    /// Zero vector.
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    /// Constructs a new `Vec2`.
    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Returns `true` if both components are finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Dot product.
    #[inline]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }

    /// Squared Euclidean length.
    #[inline]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    /// Euclidean length.
    #[inline]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    /// Clamps the vector to the unit disk (`length <= 1.0`).
    #[inline]
    pub fn clamp_unit_disk(self) -> Self {
        let len_sq = self.length_sq();
        if !len_sq.is_finite() {
            return Self::ZERO;
        }
        if len_sq > 1.0 {
            let inv = len_sq.sqrt().recip();
            Self::new(self.x * inv, self.y * inv)
        } else {
            self
        }
    }

    /// Normalizes the vector, returning `Vec2::ZERO` if near-zero or non-finite.
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        let len_sq = self.length_sq();
        if len_sq.is_finite() && len_sq > 1e-12 {
            let inv = len_sq.sqrt().recip();
            Self::new(self.x * inv, self.y * inv)
        } else {
            Self::ZERO
        }
    }
}

impl Add for Vec2 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl AddAssign for Vec2 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

/// 3D vector in meters (`+X` right, `+Y` up, `-Z` forward).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    /// Right axis (meters).
    pub x: f32,
    /// Up axis (meters).
    pub y: f32,
    /// Back axis (forward is `-Z`, meters).
    pub z: f32,
}

impl Vec3 {
    /// Zero vector.
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    /// Unit `+X` (right).
    pub const RIGHT: Self = Self {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    /// Unit `+Y` (up).
    pub const UP: Self = Self {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    /// Unit `-Z` (canonical camera/listener forward).
    pub const FORWARD: Self = Self {
        x: 0.0,
        y: 0.0,
        z: -1.0,
    };

    /// Constructs a new `Vec3`.
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Returns `true` if all components are finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Dot product.
    #[inline]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// Right-handed cross product.
    #[inline]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    /// Squared Euclidean length.
    #[inline]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    /// Euclidean length.
    #[inline]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    /// Squared distance between two points.
    #[inline]
    pub fn distance_sq(self, rhs: Self) -> f32 {
        (self - rhs).length_sq()
    }

    /// Distance between two points in meters.
    #[inline]
    pub fn distance(self, rhs: Self) -> f32 {
        self.distance_sq(rhs).sqrt()
    }

    /// Fallible normalization rejecting non-finite and near-zero vectors.
    #[inline]
    pub fn try_normalize(self) -> Result<Self, NumericError> {
        if !self.is_finite() {
            return Err(NumericError::NonFinite);
        }
        let len_sq = self.length_sq();
        if len_sq <= 1e-12 || !len_sq.is_finite() {
            return Err(NumericError::ZeroLength);
        }
        let inv = len_sq.sqrt().recip();
        Ok(self * inv)
    }

    /// Normalizes the vector, returning `Vec3::ZERO` if degenerate.
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        self.try_normalize().unwrap_or(Self::ZERO)
    }

    /// Linearly interpolates between `self` and `rhs` by `t`.
    #[inline]
    pub fn lerp(self, rhs: Self, t: f32) -> Self {
        self + (rhs - self) * t
    }
}

impl Add for Vec3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Neg for Vec3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Div<f32> for Vec3 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f32) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl AddAssign for Vec3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl SubAssign for Vec3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

/// Unit quaternion representing a right-handed rotation `(x, y, z, w)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    /// Vector X component.
    pub x: f32,
    /// Vector Y component.
    pub y: f32,
    /// Vector Z component.
    pub z: f32,
    /// Scalar component.
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Quat {
    /// Identity rotation (looking along `-Z`, `+Y` up, `+X` right).
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Constructs a quaternion from raw components.
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Returns `true` if all components are finite.
    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }

    /// Builds a rotation around a normalized axis by `angle_rad`.
    pub fn from_axis_angle(axis: Vec3, angle_rad: f32) -> Result<Self, NumericError> {
        if !angle_rad.is_finite() {
            return Err(NumericError::NonFinite);
        }
        let u = axis.try_normalize()?;
        let (s, c) = (angle_rad * 0.5).sin_cos();
        Ok(Self::new(u.x * s, u.y * s, u.z * s, c))
    }

    /// Builds a canonical FPS orientation from `yaw_rad` (around `+Y`) then `pitch_rad` (around local `+X`).
    ///
    /// Positive yaw turns left (`-Z` toward `-X`); positive pitch tilts up (`-Z` toward `+Y`).
    pub fn from_yaw_pitch(yaw_rad: f32, pitch_rad: f32) -> Self {
        let (sy, cy) = (yaw_rad * 0.5).sin_cos();
        let (sp, cp) = (pitch_rad * 0.5).sin_cos();
        let qy = Self::new(0.0, sy, 0.0, cy);
        let qp = Self::new(sp, 0.0, 0.0, cp);
        qy.mul_quat(qp).try_normalize().unwrap_or(Self::IDENTITY)
    }

    /// Quaternion dot product.
    #[inline]
    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }

    /// Hamilton product `self * rhs`.
    #[inline]
    pub fn mul_quat(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    /// Normalizes the quaternion or returns an error if non-finite/zero.
    #[inline]
    pub fn try_normalize(self) -> Result<Self, NumericError> {
        if !self.is_finite() {
            return Err(NumericError::NonFinite);
        }
        let len_sq = self.dot(self);
        if len_sq <= 1e-12 || !len_sq.is_finite() {
            return Err(NumericError::ZeroLength);
        }
        let inv = len_sq.sqrt().recip();
        Ok(Self::new(
            self.x * inv,
            self.y * inv,
            self.z * inv,
            self.w * inv,
        ))
    }

    /// Inverse of a unit quaternion (conjugate).
    #[inline]
    pub fn conjugate(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    /// Shortest-path spherical linear interpolation.
    pub fn slerp(self, mut rhs: Self, t: f32) -> Self {
        let mut d = self.dot(rhs);
        if d < 0.0 {
            d = -d;
            rhs = Self::new(-rhs.x, -rhs.y, -rhs.z, -rhs.w);
        }
        let d = d.clamp(-1.0, 1.0);
        if d > 0.9995 {
            return Self::new(
                self.x + (rhs.x - self.x) * t,
                self.y + (rhs.y - self.y) * t,
                self.z + (rhs.z - self.z) * t,
                self.w + (rhs.w - self.w) * t,
            )
            .try_normalize()
            .unwrap_or(self);
        }
        let theta = d.acos();
        let sin_theta = theta.sin();
        let w0 = ((1.0 - t) * theta).sin() / sin_theta;
        let w1 = (t * theta).sin() / sin_theta;
        Self::new(
            self.x * w0 + rhs.x * w1,
            self.y * w0 + rhs.y * w1,
            self.z * w0 + rhs.z * w1,
            self.w * w0 + rhs.w * w1,
        )
        .try_normalize()
        .unwrap_or(self)
    }

    /// Rotates a vector by this (unit) quaternion.
    #[inline]
    pub fn rotate_vec3(self, v: Vec3) -> Vec3 {
        let u = Vec3::new(self.x, self.y, self.z);
        let t = u.cross(v) * 2.0;
        v + t * self.w + u.cross(t)
    }

    /// Local `+X` (right) in world space.
    #[inline]
    pub fn right(self) -> Vec3 {
        self.rotate_vec3(Vec3::RIGHT)
    }

    /// Local `+Y` (up) in world space.
    #[inline]
    pub fn up(self) -> Vec3 {
        self.rotate_vec3(Vec3::UP)
    }

    /// Local `-Z` (canonical forward) in world space.
    #[inline]
    pub fn forward(self) -> Vec3 {
        self.rotate_vec3(Vec3::FORWARD)
    }
}

/// Orthonormal listener/camera basis (`right`, `up`, `forward`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Basis {
    /// World-space right vector (`+X` local).
    pub right: Vec3,
    /// World-space up vector (`+Y` local).
    pub up: Vec3,
    /// World-space forward vector (`-Z` local).
    pub forward: Vec3,
}

impl Default for Basis {
    fn default() -> Self {
        Self {
            right: Vec3::RIGHT,
            up: Vec3::UP,
            forward: Vec3::FORWARD,
        }
    }
}

impl Basis {
    /// Constructs a basis from an orientation quaternion.
    pub fn from_quat(q: Quat) -> Result<Self, NumericError> {
        let nq = q.try_normalize()?;
        Ok(Self {
            right: nq.right().normalize_or_zero(),
            up: nq.up().normalize_or_zero(),
            forward: nq.forward().normalize_or_zero(),
        })
    }

    /// Transforms a world-space offset vector into listener-local coordinates:
    /// `x` = right (`+`), `y` = up (`+`), `z` = forward (`+`).
    ///
    /// Note that `z > 0` means in front of the listener (convenient for audio panning/front-back cues).
    #[inline]
    pub fn world_to_listener(self, world_offset: Vec3) -> Vec3 {
        Vec3::new(
            world_offset.dot(self.right),
            world_offset.dot(self.up),
            world_offset.dot(self.forward),
        )
    }
}
