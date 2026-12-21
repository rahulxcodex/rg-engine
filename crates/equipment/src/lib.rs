//! Optional FPS equipment catalog, state machine, rational fire cadence, spread/recoil,
//! melee sweeps, and throwables for RG Engine (`docs/logic/14-equipment.md`).

#![forbid(unsafe_code)]

pub mod attack;
pub mod catalog;
pub mod state;

/// Errors returned by equipment validation, inventory transfers, and attack resolution.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EquipmentError {
    /// Invalid weapon/item definition or negative cost.
    #[error("invalid equipment definition: {0}")]
    Invalid(String),
    /// Conflicting attachment or missing required socket.
    #[error("incompatible equipment config: {0}")]
    Incompatible(String),
    /// Inventory capacity or slot limit exceeded.
    #[error("inventory limit exceeded")]
    InventoryFull,
    /// Infrastructure error bubbled from `rg-infra`.
    #[error(transparent)]
    Infra(#[from] rg_infra::InfraError),
}
