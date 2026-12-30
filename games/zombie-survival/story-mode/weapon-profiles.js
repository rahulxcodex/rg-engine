/**
 * Campaign weapon view-model & animation profile registry.
 * Maps Rust weapon IDs to view-model GLBs, clip availability, and ballistic profiles.
 * Swap key remains gated until each equipped weapon has its own validated model and clips.
 */

export const WEAPON_PROFILES = {
  AR30: {
    id: 'AR30',
    icId: 'IC61',
    name: 'AR-30 Field Rifle',
    model: 'rifle',
    heroModel: 'rifle-hero',
    hasDedicatedClips: true,
    clipPrefix: 'ART02_AR30_',
    clips: ['Fire', 'Reload_Empty', 'Reload_Tactical'],
    muzzleSpeedMps: 850,
    sightHeightM: 0.06,
    zeroDistM: 50,
    magCapacity: 30,
    baseDamage: 42,
    noiseM: 32,
    readyForSwap: true,
  },
  Rainline: {
    id: 'Rainline',
    icId: 'IC62',
    name: 'Rainline R18',
    model: 'ic62_rainline_r18',
    heroModel: 'ic62_rainline_r18',
    hasDedicatedClips: true,
    clipPrefix: 'IC62_',
    clips: ['Fire'],
    muzzleSpeedMps: 760,
    sightHeightM: 0.055,
    zeroDistM: 50,
    magCapacity: 18,
    baseDamage: 44,
    noiseM: 30,
    readyForSwap: false, // fire clip only; reload clips and non-AR30 view binding pending
  },
  KilnBell: {
    id: 'KilnBell',
    icId: 'IC63',
    name: 'Kiln Bell K4',
    model: 'ic63_kiln_bell_k4',
    heroModel: 'ic63_kiln_bell_k4',
    hasDedicatedClips: false, // fire clip only; full reload clips pending
    clipPrefix: 'IC63_',
    clips: ['Fire'],
    muzzleSpeedMps: 680,
    sightHeightM: 0.05,
    zeroDistM: 35,
    magCapacity: 12,
    baseDamage: 52,
    noiseM: 38,
    readyForSwap: false,
  },
  Snowglass: {
    id: 'Snowglass',
    icId: 'IC64',
    name: 'Snowglass S3',
    model: 'ic64_snowglass_s3',
    heroModel: 'ic64_snowglass_s3',
    hasDedicatedClips: false, // fire clip only; full reload clips pending
    clipPrefix: 'IC64_',
    clips: ['Fire'],
    muzzleSpeedMps: 620,
    sightHeightM: 0.048,
    zeroDistM: 25,
    magCapacity: 15,
    baseDamage: 38,
    noiseM: 18,
    readyForSwap: false,
  },
  Ferryman: {
    id: 'Ferryman',
    icId: 'IC65',
    name: 'Ferryman',
    model: 'ic65_ferryman',
    heroModel: 'ic65_ferryman',
    hasDedicatedClips: false, // fire clip only; full reload clips pending
    clipPrefix: 'IC65_',
    clips: ['Fire'],
    muzzleSpeedMps: 720,
    sightHeightM: 0.052,
    zeroDistM: 40,
    magCapacity: 8,
    baseDamage: 60,
    noiseM: 36,
    readyForSwap: false,
  },
  P15: {
    id: 'P15',
    icId: 'P15',
    name: 'P15 Service Pistol',
    model: 'rifle', // falls back to rifle proxy until dedicated P15 GLB is exported
    heroModel: 'rifle',
    hasDedicatedClips: false,
    clipPrefix: '',
    clips: [],
    muzzleSpeedMps: 360,
    sightHeightM: 0.032,
    zeroDistM: 25,
    magCapacity: 15,
    baseDamage: 26,
    noiseM: 22,
    readyForSwap: false,
  },
};

export function resolveWeaponProfile(weaponIdOrIc) {
  if (!weaponIdOrIc) return WEAPON_PROFILES.AR30;
  const raw = String(weaponIdOrIc);
  if (WEAPON_PROFILES[raw]) return WEAPON_PROFILES[raw];
  return (
    Object.values(WEAPON_PROFILES).find(
      (p) => p.icId === raw || raw.toLowerCase().includes(p.id.toLowerCase()),
    ) ?? WEAPON_PROFILES.AR30
  );
}

export function canExposeSwapKey(equippedIds = []) {
  return (
    Array.isArray(equippedIds) &&
    equippedIds.length > 1 &&
    equippedIds.every((id) => resolveWeaponProfile(id).readyForSwap)
  );
}
