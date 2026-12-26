//! Phase 1 pickup register (IC01–IC65), playable inventory, consumables/throwables,
//! seeded supply generation, crafting recipes, and depot trading.

use crate::gear::{ToolId, ToolInstance, Wearables};
use crate::weapons::{WeaponInstance, find_weapon};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Production disposition for each atlas subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceKind {
    /// Matching export exists for import testing.
    Take,
    /// Extract named part, fit, rig, or finish it.
    Adapt,
    /// Commission new addition.
    New,
}

/// One row of the 65-subject pickup register (`IC01`–`IC60` + `IC61`–`IC65`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickupEntry {
    /// Stable icon ID (`IC01`–`IC65`).
    pub ic_id: &'static str,
    /// Human-readable item name.
    pub name: &'static str,
    /// Unit mass in kg.
    pub mass_kg: f32,
    /// Base carry cap (before olive pack doubling).
    pub base_cap: u16,
    /// Inventory slot label.
    pub slot: &'static str,
    /// Asset source disposition.
    pub source_kind: SourceKind,
    /// True if doubled by the olive pack (`IC08`).
    pub doubled_by_pack: bool,
}

/// All 65 Phase 1 subjects (`IC01`–`IC60` original icon register + `IC61`–`IC65` new guns).
pub const PICKUP_REGISTER: [PickupEntry; 65] = [
    PickupEntry {
        ic_id: "IC01",
        name: "ammo carton",
        mass_kg: 0.015,
        base_cap: 150,
        slot: "Reserve round",
        source_kind: SourceKind::Take,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC02",
        name: "medkit",
        mass_kg: 0.45,
        base_cap: 3,
        slot: "Inventory",
        source_kind: SourceKind::Take,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC03",
        name: "plate",
        mass_kg: 0.75,
        base_cap: 3,
        slot: "Inventory",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC04",
        name: "boost",
        mass_kg: 0.2,
        base_cap: 2,
        slot: "Inventory",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC05",
        name: "frag",
        mass_kg: 0.35,
        base_cap: 3,
        slot: "Inventory",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC06",
        name: "smoke",
        mass_kg: 0.32,
        base_cap: 2,
        slot: "Inventory",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC07",
        name: "stun",
        mass_kg: 0.28,
        base_cap: 2,
        slot: "Inventory",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: true,
    },
    PickupEntry {
        ic_id: "IC08",
        name: "olive pack",
        mass_kg: 0.6,
        base_cap: 1,
        slot: "Inventory",
        source_kind: SourceKind::Take,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC09",
        name: "weapon case",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Opened in world",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC10",
        name: "AR-30",
        mass_kg: 3.3,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Take,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC11",
        name: "S8",
        mass_kg: 3.7,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Take,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC12",
        name: "P15",
        mass_kg: 0.9,
        base_cap: 1,
        slot: "Pistol",
        source_kind: SourceKind::Take,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC13",
        name: "service rifle",
        mass_kg: 4.1,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC14",
        name: "coil carbine",
        mass_kg: 2.8,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC15",
        name: "rescue bow",
        mass_kg: 1.8,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC16",
        name: "flare pistol",
        mass_kg: 0.7,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC17",
        name: "pry bar",
        mass_kg: 1.4,
        base_cap: 1,
        slot: "Melee",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC18",
        name: "hatchet",
        mass_kg: 0.85,
        base_cap: 1,
        slot: "Melee",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC19",
        name: "dock hook",
        mass_kg: 1.2,
        base_cap: 1,
        slot: "Melee",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC20",
        name: "scrap",
        mass_kg: 0.15,
        base_cap: 12,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC21",
        name: "cloth",
        mass_kg: 0.05,
        base_cap: 12,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC22",
        name: "resin",
        mass_kg: 0.08,
        base_cap: 12,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC23",
        name: "wire",
        mass_kg: 0.05,
        base_cap: 12,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC24",
        name: "cell",
        mass_kg: 0.35,
        base_cap: 12,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC25",
        name: "ration",
        mass_kg: 0.3,
        base_cap: 3,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC26",
        name: "water flask",
        mass_kg: 0.55,
        base_cap: 2,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC27",
        name: "filter",
        mass_kg: 0.1,
        base_cap: 3,
        slot: "Components",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC28",
        name: "patch lead",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC29",
        name: "striker",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC30",
        name: "line launcher",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC31",
        name: "survey lens",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC32",
        name: "descent kit",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC33",
        name: "hooded lamp",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC34",
        name: "tin decoy",
        mass_kg: 0.28,
        base_cap: 3,
        slot: "Field gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC35",
        name: "wrap",
        mass_kg: 0.06,
        base_cap: 3,
        slot: "Field gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC36",
        name: "brace",
        mass_kg: 0.4,
        base_cap: 3,
        slot: "Field gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC37",
        name: "bolt bundle",
        mass_kg: 0.045,
        base_cap: 12,
        slot: "Bolt",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC38",
        name: "flare refill",
        mass_kg: 0.09,
        base_cap: 6,
        slot: "Flare",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC39",
        name: "shift token",
        mass_kg: 0.0,
        base_cap: 1,
        slot: "Protected gear",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC40",
        name: "low optic",
        mass_kg: 0.25,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC41",
        name: "reflector",
        mass_kg: 0.15,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC42",
        name: "muzzle brake",
        mass_kg: 0.12,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC43",
        name: "sling",
        mass_kg: 0.1,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC44",
        name: "rubber grip",
        mass_kg: 0.08,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC45",
        name: "padded stock",
        mass_kg: 0.25,
        base_cap: 1,
        slot: "Fittings",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC46",
        name: "rain shell",
        mass_kg: 0.5,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC47",
        name: "quilted jacket",
        mass_kg: 1.5,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC48",
        name: "quiet soles",
        mass_kg: 0.5,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC49",
        name: "wading boots",
        mass_kg: 1.0,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC50",
        name: "mechanic gloves",
        mass_kg: 0.18,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC51",
        name: "climber gloves",
        mass_kg: 0.2,
        base_cap: 1,
        slot: "Clothing",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC52",
        name: "bottle",
        mass_kg: 0.18,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC53",
        name: "chalk pouch",
        mass_kg: 0.15,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC54",
        name: "cold flare stick",
        mass_kg: 0.1,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC55",
        name: "paint pot",
        mass_kg: 0.3,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC56",
        name: "antiseptic",
        mass_kg: 0.12,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC57",
        name: "heating sachet",
        mass_kg: 0.08,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC58",
        name: "coffee",
        mass_kg: 0.18,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC59",
        name: "trauma pad",
        mass_kg: 0.22,
        base_cap: 3,
        slot: "Utilities",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC60",
        name: "fuel can",
        mass_kg: 1.0,
        base_cap: 4,
        slot: "Fuel unit in one can",
        source_kind: SourceKind::Adapt,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC61",
        name: "Tram Clerk T6",
        mass_kg: 1.25,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC62",
        name: "Rainline R18",
        mass_kg: 2.65,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC63",
        name: "Kiln Bell K4",
        mass_kg: 3.35,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC64",
        name: "Snowglass S3",
        mass_kg: 4.35,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
    PickupEntry {
        ic_id: "IC65",
        name: "Ferryman F2",
        mass_kg: 1.6,
        base_cap: 1,
        slot: "Long slot",
        source_kind: SourceKind::New,
        doubled_by_pack: false,
    },
];

/// Workshop vouchers are credit, separate from the 65 physical icon subjects.
const FITTING_VOUCHER: PickupEntry = PickupEntry {
    ic_id: "VOUCHER",
    name: "fitting voucher",
    mass_kg: 0.0,
    base_cap: u16::MAX,
    slot: "Depot",
    source_kind: SourceKind::New,
    doubled_by_pack: false,
};

/// Looks up a pickup or workshop credit by its loot ID.
pub fn find_pickup(ic_id: &str) -> Option<&'static PickupEntry> {
    PICKUP_REGISTER
        .iter()
        .chain([&FITTING_VOUCHER])
        .find(|p| p.ic_id == ic_id)
}

/// Consumable / throwable action outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseOutcome {
    /// Action completed and consumed one item.
    Consumed,
    /// Interrupted by damage before completion; item NOT consumed.
    InterruptedNoSpend,
    /// Release blocked by a wall near the hand; item NOT consumed.
    BlockedByWall,
    /// Canceled before release; item NOT consumed.
    Canceled,
    /// Item not in stock or already active.
    Unavailable,
}

/// Dedicated throwable fuse & radius constants (60 Hz ticks).
pub const GRENADE_FUSE_TICKS: u16 = 78;
pub const FRAG_BLAST_RANGE_M: f32 = 8.0;
pub const STUN_RANGE_M: f32 = 8.0;
pub const SMOKE_COVER_TICKS: u16 = 510; // 8.5 s
pub const TIN_DECOY_NOISE_M: f32 = 38.0;
pub const BOTTLE_NOISE_M: f32 = 22.0;

/// Inventory errors preventing duplication or invalid transfers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryError {
    /// Pickup would exceed item carry cap.
    AtCap { remaining: u16 },
    /// Unknown icon ID.
    UnknownItem,
    /// Not enough stock to spend or store.
    InsufficientStock,
    /// Removing a pack would leave carried stock over capacity.
    PackRequired,
    /// No free long slot available.
    LongSlotsFull,
}

/// Playable Story Mode inventory centered around Lev's hands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Inventory {
    /// Two long weapon slots (AR-30, S8, service rifle, coil carbine, bow, flare pistol, IC61–IC65).
    pub long_slots: [Option<WeaponInstance>; 2],
    /// Permanent P15 sidearm (always reachable, unlimited reserve).
    pub p15: WeaponInstance,
    /// Single melee/contact tool slot.
    pub tool: ToolInstance,
    /// Equipped wearables (max 1 per slot).
    pub wearables: Wearables,
    /// True once the olive pack (`IC08`) is picked up; doubles caps for ammo/kits/plates/boosts/frag/smoke/stun.
    pub olive_pack: bool,
    /// Optional utility temporarily swapped into the belt wheel.
    pub wheel_utility: Option<String>,
    /// Player's preferred belt utility restored after a mission loan.
    pub preferred_utility: Option<String>,
    /// Item counts keyed by icon ID (`IC01`–`IC60`).
    pub items: BTreeMap<String, u16>,
    /// Named storage chest counts keyed by icon ID (no duplication on transfer).
    pub chest: BTreeMap<String, u16>,
    /// Depot ticket balance.
    pub depot_tickets: u32,
}

impl Inventory {
    /// Standard M01 opening loadout from Phase 1:
    /// AR-30 30/90, P15 15, pry bar, 2 kits, 1 plate, 1 boost, 2 frags, 1 smoke, 1 stun.
    /// Olive pack stays on the street (`olive_pack = false`).
    pub fn standard_m01_start() -> Self {
        let mut items = BTreeMap::new();
        items.insert("IC01".to_string(), 90); // primary reserve
        items.insert("IC02".to_string(), 2); // medkits
        items.insert("IC03".to_string(), 1); // armor plate
        items.insert("IC04".to_string(), 1); // boost
        items.insert("IC05".to_string(), 2); // frags
        items.insert("IC06".to_string(), 1); // smoke
        items.insert("IC07".to_string(), 1); // stun

        Self {
            long_slots: [WeaponInstance::loaded("ar30"), None],
            p15: WeaponInstance::loaded("p15").expect("p15 exists"),
            tool: ToolInstance::new(ToolId::PryBar),
            wearables: Wearables::default(),
            olive_pack: false,
            wheel_utility: None,
            preferred_utility: None,
            items,
            chest: BTreeMap::new(),
            depot_tickets: 0,
        }
    }

    /// Carry cap for an icon ID, honoring the olive pack doubling and Field Care rank 3 (+1 kit).
    pub fn cap_for(&self, ic_id: &str, field_care_rank3: bool) -> u16 {
        let Some(entry) = find_pickup(ic_id) else {
            return 0;
        };
        let mut cap = if self.olive_pack && entry.doubled_by_pack {
            entry.base_cap.saturating_mul(2)
        } else {
            entry.base_cap
        };
        if ic_id == "IC02" && field_care_rank3 {
            cap = cap.saturating_add(1);
        }
        cap
    }

    /// Current carried quantity of an item.
    pub fn count(&self, ic_id: &str) -> u16 {
        if ic_id == "IC08" {
            return u16::from(self.olive_pack);
        }
        self.items.get(ic_id).copied().unwrap_or(0)
    }

    /// Picks up `qty` units without exceeding cap.
    pub fn pickup(
        &mut self,
        ic_id: &str,
        qty: u16,
        field_care_rank3: bool,
    ) -> Result<(), InventoryError> {
        let cap = self.cap_for(ic_id, field_care_rank3);
        if cap == 0 {
            return Err(InventoryError::UnknownItem);
        }
        let cur = self.count(ic_id);
        let remaining = cap.saturating_sub(cur);
        if qty > remaining {
            return Err(InventoryError::AtCap { remaining });
        }
        if ic_id == "IC08" {
            self.olive_pack = cur + qty == 1;
        } else {
            self.items.insert(ic_id.to_string(), cur + qty);
        }
        Ok(())
    }

    /// Transfers `qty` units from carried inventory to the named chest (never duplicates).
    pub fn store_in_chest(&mut self, ic_id: &str, qty: u16) -> Result<(), InventoryError> {
        let cur = self.count(ic_id);
        if cur < qty {
            return Err(InventoryError::InsufficientStock);
        }
        let stored = self.chest.get(ic_id).copied().unwrap_or(0);
        let new_count = stored.checked_add(qty).ok_or(InventoryError::AtCap {
            remaining: u16::MAX - stored,
        })?;
        if ic_id == "IC08" {
            if qty != 0
                && PICKUP_REGISTER
                    .iter()
                    .any(|entry| entry.doubled_by_pack && self.count(entry.ic_id) > entry.base_cap)
            {
                return Err(InventoryError::PackRequired);
            }
            self.olive_pack = cur != qty;
        } else {
            self.items.insert(ic_id.to_string(), cur - qty);
        }
        self.chest.insert(ic_id.to_string(), new_count);
        Ok(())
    }

    /// Withdraws `qty` units from the named chest into carried inventory (never duplicates).
    pub fn withdraw_from_chest(
        &mut self,
        ic_id: &str,
        qty: u16,
        field_care_rank3: bool,
    ) -> Result<(), InventoryError> {
        let stored = self.chest.get(ic_id).copied().unwrap_or(0);
        if stored < qty {
            return Err(InventoryError::InsufficientStock);
        }
        self.pickup(ic_id, qty, field_care_rank3)?;
        self.chest.insert(ic_id.to_string(), stored - qty);
        Ok(())
    }

    /// Equips a long-slot weapon (including IC61–IC65). Preserves loaded magazine on existing guns.
    pub fn equip_long_weapon(
        &mut self,
        slot: usize,
        weapon: WeaponInstance,
    ) -> Result<Option<WeaponInstance>, InventoryError> {
        if slot >= 2 || !weapon.def().occupies_long_slot {
            return Err(InventoryError::LongSlotsFull);
        }
        Ok(self.long_slots[slot].replace(weapon))
    }

    /// Uses a consumable (`IC02`–`IC04`, `IC35`, `IC56`–`IC59`). Hurt interrupts before completion without consuming.
    pub fn use_consumable(&mut self, ic_id: &str, interrupted_by_hurt: bool) -> UseOutcome {
        if !matches!(
            ic_id,
            "IC02" | "IC03" | "IC04" | "IC35" | "IC56" | "IC57" | "IC58" | "IC59"
        ) || self.count(ic_id) == 0
        {
            return UseOutcome::Unavailable;
        }
        if interrupted_by_hurt {
            return UseOutcome::InterruptedNoSpend;
        }
        let cur = self.count(ic_id);
        self.items.insert(ic_id.to_string(), cur - 1);
        UseOutcome::Consumed
    }

    /// Throws a grenade or utility. Cancel before release or wall near hand never consumes stock.
    pub fn throw_item(&mut self, ic_id: &str, canceled: bool, wall_near_hand: bool) -> UseOutcome {
        if !matches!(
            ic_id,
            "IC05" | "IC06" | "IC07" | "IC34" | "IC52" | "IC53" | "IC54" | "IC55"
        ) || self.count(ic_id) == 0
        {
            return UseOutcome::Unavailable;
        }
        if canceled {
            return UseOutcome::Canceled;
        }
        if wall_near_hand {
            return UseOutcome::BlockedByWall;
        }
        let cur = self.count(ic_id);
        self.items.insert(ic_id.to_string(), cur - 1);
        UseOutcome::Consumed
    }

    /// Selects a temporary utility via the wheel and restores preferred belt after loan.
    pub fn select_utility_loan(&mut self, ic_id: &str) {
        if self.preferred_utility.is_none() {
            self.preferred_utility = self.wheel_utility.clone();
        }
        self.wheel_utility = Some(ic_id.to_string());
    }

    /// Restores the player's preferred utility after a mission loan ends.
    pub fn restore_preferred_utility(&mut self) {
        self.wheel_utility = self.preferred_utility.take();
    }

    /// Total carried mass in kg (loaded rounds count within weapon mass per plan; includes fitted attachments).
    pub fn total_mass_kg(&self) -> f32 {
        let weapon_mass = |w: &WeaponInstance| -> f32 {
            let mut m = w.def().mass_kg;
            if let Some(id) = w
                .sight_fitting
                .as_deref()
                .and_then(crate::gear::FittingId::from_ic_id)
            {
                m += id.mass_kg();
            }
            if let Some(id) = w
                .handling_fitting
                .as_deref()
                .and_then(crate::gear::FittingId::from_ic_id)
            {
                m += id.mass_kg();
            }
            m
        };
        let mut mass = self.wearables.mass_kg() + weapon_mass(&self.p15);
        if self.olive_pack {
            mass += 0.6;
        }
        for slot in self.long_slots.iter().flatten() {
            mass += weapon_mass(slot);
        }
        mass += crate::gear::tool_def(self.tool.id).mass_kg;
        for (ic_id, &qty) in &self.items {
            if let Some(entry) = find_pickup(ic_id) {
                mass += entry.mass_kg * f32::from(qty);
            }
        }
        mass
    }

    /// Verifies that the fallback route remains playable even with zero primary reserve.
    pub fn can_fallback_at_empty_reserve(&self) -> bool {
        self.p15.def_id == "p15"
            && find_weapon("p15")
                .is_some_and(|d| d.ammo_pool == crate::weapons::AmmoPool::UnlimitedP15)
    }

    /// Applies one crafting recipe if ingredients are present.
    /// Honors `MechanicGloves` (`IC50`) scrap discount (minimum 1) on bench tool repair.
    pub fn craft(
        &mut self,
        recipe: RecipeId,
        field_care_rank3: bool,
    ) -> Result<(), InventoryError> {
        let def = recipe_def(recipe);
        let effective_need = |ic_id: &str, need: u16| -> u16 {
            if recipe == RecipeId::RepairTool && ic_id == "IC20" {
                u16::from(self.wearables.repair_scrap_cost(need as u8))
            } else {
                need
            }
        };
        for &(ic_id, need) in def.inputs {
            if self.count(ic_id) < effective_need(ic_id, need) {
                return Err(InventoryError::InsufficientStock);
            }
        }
        // Check cap before deducting inputs (all-or-nothing).
        if def.output_qty > 0
            && self.count(def.output_ic) + def.output_qty
                > self.cap_for(def.output_ic, field_care_rank3)
        {
            let remaining = self
                .cap_for(def.output_ic, field_care_rank3)
                .saturating_sub(self.count(def.output_ic));
            return Err(InventoryError::AtCap { remaining });
        }
        for &(ic_id, need) in def.inputs {
            let cur = self.count(ic_id);
            self.items
                .insert(ic_id.to_string(), cur - effective_need(ic_id, need));
        }
        if def.output_qty > 0 {
            let cur = self.count(def.output_ic);
            self.items
                .insert(def.output_ic.to_string(), cur + def.output_qty);
        }
        if recipe == RecipeId::RepairTool {
            self.tool.repair(40);
        }
        Ok(())
    }

    /// Buys a depot item using depot tickets.
    pub fn buy_from_depot(
        &mut self,
        item: TradeItem,
        field_care_rank3: bool,
    ) -> Result<(), InventoryError> {
        let price = item.buy_price();
        if self.depot_tickets < price {
            return Err(InventoryError::InsufficientStock);
        }
        self.pickup(item.ic_id(), item.qty(), field_care_rank3)?;
        self.depot_tickets -= price;
        Ok(())
    }

    /// Sells a depot item for half buy price rounded down (buyback excepted).
    pub fn sell_to_depot(
        &mut self,
        item: TradeItem,
        is_buyback: bool,
    ) -> Result<u32, InventoryError> {
        let qty = item.qty();
        if self.count(item.ic_id()) < qty {
            return Err(InventoryError::InsufficientStock);
        }
        let payout = if is_buyback {
            item.buy_price()
        } else {
            item.buy_price() / 2
        };
        let cur = self.count(item.ic_id());
        self.items.insert(item.ic_id().to_string(), cur - qty);
        self.depot_tickets += payout;
        Ok(payout)
    }

    /// Consumes one water-filter charge (each `IC27` filter cleans 3 flask fills).
    /// `uses_left` tracks remaining charges (`0..=3`) on the active filter.
    pub fn clean_flask_fill(&mut self, uses_left: &mut u8) -> Result<(), InventoryError> {
        if *uses_left == 0 {
            let filters = self.count("IC27");
            if filters == 0 {
                return Err(InventoryError::InsufficientStock);
            }
            self.items.insert("IC27".to_string(), filters - 1);
            *uses_left = 3;
        }
        *uses_left -= 1;
        Ok(())
    }

    /// Returns all 65 atlas subjects with live carried counts, caps, and chest quantities.
    pub fn register_snapshot(&self, field_care_rank3: bool) -> Vec<RegisterSnapshotRow> {
        PICKUP_REGISTER
            .iter()
            .map(|entry| RegisterSnapshotRow {
                ic_id: entry.ic_id,
                name: entry.name,
                slot: entry.slot,
                mass_kg: entry.mass_kg,
                carried: self.count(entry.ic_id),
                cap: self.cap_for(entry.ic_id, field_care_rank3),
                chest: self.chest.get(entry.ic_id).copied().unwrap_or(0),
            })
            .collect()
    }
}

/// Serializable row for inspecting the 65-subject register in the browser host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisterSnapshotRow {
    pub ic_id: &'static str,
    pub name: &'static str,
    pub slot: &'static str,
    pub mass_kg: f32,
    pub carried: u16,
    pub cap: u16,
    pub chest: u16,
}

/// Container families for deterministic supply generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContainerFamily {
    /// Clinic lockbox / cupboard.
    Clinic,
    /// Home kitchen.
    Kitchen,
    /// Abandoned vehicle.
    Vehicle,
    /// Rail or guard post.
    RailOrGuard,
    /// Workshop bench / cabinet.
    Workshop,
    /// Trail or ferry kit.
    TrailOrFerry,
}

/// Deterministic loot roll (`1..=100`) mapped from a stable container seed.
pub fn deterministic_d100(seed: u64) -> u8 {
    // SplitMix64 finalizer for stable, zero-dependency determinism.
    let mut x = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    ((x % 100) + 1) as u8
}

/// One rolled bonus supply item from a searchable container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootDrop {
    /// Icon ID (`ICxx`) or `"VOUCHER"` for a fitting voucher.
    pub ic_id: &'static str,
    /// Quantity dropped.
    pub qty: u16,
}

/// Evaluates the exact Phase 1 container bonus roll table.
pub fn roll_container(seed: u64, family: ContainerFamily) -> LootDrop {
    let r = deterministic_d100(seed);
    match (family, r) {
        (ContainerFamily::Clinic, 1..=45) => LootDrop {
            ic_id: "IC35",
            qty: 1,
        }, // Wrap
        (ContainerFamily::Clinic, 46..=75) => LootDrop {
            ic_id: "IC56",
            qty: 1,
        }, // Antiseptic
        (ContainerFamily::Clinic, 76..=95) => LootDrop {
            ic_id: "IC02",
            qty: 1,
        }, // Medkit
        (ContainerFamily::Clinic, _) => LootDrop {
            ic_id: "IC59",
            qty: 1,
        }, // Trauma pad

        (ContainerFamily::Kitchen, 1..=45) => LootDrop {
            ic_id: "IC25",
            qty: 1,
        }, // Ration
        (ContainerFamily::Kitchen, 46..=75) => LootDrop {
            ic_id: "IC52",
            qty: 1,
        }, // Bottle
        (ContainerFamily::Kitchen, 76..=95) => LootDrop {
            ic_id: "IC58",
            qty: 1,
        }, // Coffee
        (ContainerFamily::Kitchen, _) => LootDrop {
            ic_id: "IC04",
            qty: 1,
        }, // Boost

        (ContainerFamily::Vehicle, 1..=45) => LootDrop {
            ic_id: "IC20",
            qty: 2,
        }, // 2 scrap
        (ContainerFamily::Vehicle, 46..=75) => LootDrop {
            ic_id: "IC60",
            qty: 1,
        }, // 1 fuel
        (ContainerFamily::Vehicle, 76..=95) => LootDrop {
            ic_id: "IC24",
            qty: 1,
        }, // Cell
        (ContainerFamily::Vehicle, _) => LootDrop {
            ic_id: "IC03",
            qty: 1,
        }, // Plate

        (ContainerFamily::RailOrGuard, 1..=45) => LootDrop {
            ic_id: "IC01",
            qty: 30,
        }, // 30 ammo
        (ContainerFamily::RailOrGuard, 46..=75) => LootDrop {
            ic_id: "IC03",
            qty: 1,
        }, // Plate
        (ContainerFamily::RailOrGuard, 76..=95) => LootDrop {
            ic_id: if r.is_multiple_of(2) { "IC06" } else { "IC07" }, // Smoke or stun
            qty: 1,
        },
        (ContainerFamily::RailOrGuard, _) => LootDrop {
            ic_id: "IC05",
            qty: 1,
        }, // Frag

        (ContainerFamily::Workshop, 1..=45) => LootDrop {
            ic_id: "IC20",
            qty: 2,
        }, // 2 scrap
        (ContainerFamily::Workshop, 46..=75) => LootDrop {
            ic_id: "IC23",
            qty: 1,
        }, // Wire
        (ContainerFamily::Workshop, 76..=95) => LootDrop {
            ic_id: "IC22",
            qty: 1,
        }, // Resin
        (ContainerFamily::Workshop, _) => LootDrop {
            ic_id: "VOUCHER",
            qty: 1,
        }, // Fitting voucher

        (ContainerFamily::TrailOrFerry, 1..=45) => LootDrop {
            ic_id: "IC26",
            qty: 1,
        }, // Flask fill
        (ContainerFamily::TrailOrFerry, 46..=75) => LootDrop {
            ic_id: "IC37",
            qty: 2,
        }, // 2 bolts
        (ContainerFamily::TrailOrFerry, 76..=95) => LootDrop {
            ic_id: "IC54",
            qty: 1,
        }, // Cold flare stick
        (ContainerFamily::TrailOrFerry, _) => LootDrop {
            ic_id: "IC27",
            qty: 1,
        }, // Filter
    }
}

/// Guaranteed opening expedition cache: 1 field heal, 30 compatible rounds, 1 utility.
pub fn opening_cache() -> [LootDrop; 3] {
    [
        LootDrop {
            ic_id: "IC35",
            qty: 1,
        }, // field wrap
        LootDrop {
            ic_id: "IC01",
            qty: 30,
        }, // 30 rounds
        LootDrop {
            ic_id: "IC52",
            qty: 1,
        }, // utility (bottle)
    ]
}

/// Roughly 1 in 5 ordinary infected carries a remnant/material.
pub fn infected_carries_drop(entity_seed: u64) -> bool {
    deterministic_d100(entity_seed) <= 20
}

/// Persistent container state so reloading never rerolls contents.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerState {
    /// Stable per-container seed.
    pub seed: u64,
    /// Container family.
    pub family: ContainerFamily,
    /// Remaining quantity after loot takes.
    pub remaining: u16,
    /// True if this container belongs to a home (cleared homes never refill).
    pub is_home: bool,
    /// True if depot already received its act-transition resupply.
    pub resupplied_this_act: bool,
}

impl ContainerState {
    /// Creates a new searchable container whose drop is fixed by `seed`.
    pub fn new(seed: u64, family: ContainerFamily, is_home: bool) -> Self {
        let drop = roll_container(seed, family);
        Self {
            seed,
            family,
            remaining: drop.qty,
            is_home,
            resupplied_this_act: false,
        }
    }

    /// Takes up to `qty` from the container (never rerolls).
    pub fn take(&mut self, qty: u16) -> u16 {
        let taken = qty.min(self.remaining);
        self.remaining -= taken;
        taken
    }

    /// Resupplies depot containers once at act transition; cleared homes never refill.
    pub fn act_transition_resupply(&mut self) -> bool {
        if self.is_home || self.resupplied_this_act {
            return false;
        }
        self.remaining = roll_container(self.seed, self.family).qty;
        self.resupplied_this_act = true;
        true
    }
}

/// Phase 1 crafting recipes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecipeId {
    /// 2 cloth -> 1 field wrap.
    FieldWrap,
    /// 1 scrap + 1 wire -> 1 tin decoy.
    TinDecoy,
    /// 1 water + 1 ration -> 2 coffees.
    StoveCoffee,
    /// 2 cloth + 1 resin -> 1 three-use filter.
    Filter,
    /// 2 scrap + 1 resin -> restore 40 tool condition.
    RepairTool,
    /// 2 scrap + 1 wire -> 1 door brace.
    Brace,
    /// 1 scrap + 1 cloth -> 2 bolts.
    Bolts,
    /// 1 resin + 1 cloth -> 1 heating sachet.
    HeatingSachet,
}

/// Recipe definition.
pub struct RecipeDef {
    /// Ingredient `(ic_id, qty)` list.
    pub inputs: &'static [(&'static str, u16)],
    /// Output icon ID.
    pub output_ic: &'static str,
    /// Output quantity.
    pub output_qty: u16,
}

/// Returns the static recipe definition.
pub fn recipe_def(id: RecipeId) -> RecipeDef {
    match id {
        RecipeId::FieldWrap => RecipeDef {
            inputs: &[("IC21", 2)],
            output_ic: "IC35",
            output_qty: 1,
        },
        RecipeId::TinDecoy => RecipeDef {
            inputs: &[("IC20", 1), ("IC23", 1)],
            output_ic: "IC34",
            output_qty: 1,
        },
        RecipeId::StoveCoffee => RecipeDef {
            inputs: &[("IC26", 1), ("IC25", 1)],
            output_ic: "IC58",
            output_qty: 2,
        },
        RecipeId::Filter => RecipeDef {
            inputs: &[("IC21", 2), ("IC22", 1)],
            output_ic: "IC27",
            output_qty: 1,
        },
        RecipeId::RepairTool => RecipeDef {
            inputs: &[("IC20", 2), ("IC22", 1)],
            output_ic: "IC20",
            output_qty: 0,
        },
        RecipeId::Brace => RecipeDef {
            inputs: &[("IC20", 2), ("IC23", 1)],
            output_ic: "IC36",
            output_qty: 1,
        },
        RecipeId::Bolts => RecipeDef {
            inputs: &[("IC20", 1), ("IC21", 1)],
            output_ic: "IC37",
            output_qty: 2,
        },
        RecipeId::HeatingSachet => RecipeDef {
            inputs: &[("IC22", 1), ("IC21", 1)],
            output_ic: "IC57",
            output_qty: 1,
        },
    }
}

/// Depot ticket payouts.
pub const SALVAGE_BUNDLE_TICKETS: u32 = 4;
pub const SIDE_STORY_TICKETS: u32 = 12;

/// Items tradable at depots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TradeItem {
    Ration,
    Wrap,
    Ammo,
    Fuel,
    Plate,
    Kit,
    Fitting(crate::gear::FittingId),
}

impl TradeItem {
    /// Buy price in depot tickets.
    pub fn buy_price(self) -> u32 {
        match self {
            Self::Ration => 3,
            Self::Wrap => 4,
            Self::Ammo => 8,
            Self::Fuel => 5,
            Self::Plate => 10,
            Self::Kit => 12,
            Self::Fitting(_) => 20,
        }
    }

    /// Icon ID.
    pub fn ic_id(self) -> &'static str {
        match self {
            Self::Ration => "IC25",
            Self::Wrap => "IC35",
            Self::Ammo => "IC01",
            Self::Fuel => "IC60",
            Self::Plate => "IC03",
            Self::Kit => "IC02",
            Self::Fitting(id) => id.ic_id(),
        }
    }

    /// Bundle quantity.
    pub fn qty(self) -> u16 {
        match self {
            Self::Ammo => 30,
            _ => 1,
        }
    }
}
