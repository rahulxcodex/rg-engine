/**
 * Campaign weapon view-model & animation profile registry.
 * Maps Rust weapon IDs to view-model GLBs, clip availability, and ballistic profiles.
 * readyForSwap indicates complete clip coverage. Other rigs use the shared reload pose.
 */

export const WEAPON_PROFILES = {
  AR30: {
    id: 'AR30',
    icId: 'IC10',
    name: 'AR-30 Field Rifle',
    model: 'rifle',
    heroModel: 'rifle-hero',
    hasDedicatedClips: true,
    clipPrefix: 'ART02_AR30_',
    clips: ['Fire', 'Reload_Empty', 'Reload_Tactical'],
    muzzleSpeedMps: 850,
    sightHeightM: 0.06,
    zeroDistM: 50,
    rustId: 'ar30', magCapacity: 30, baseDamage: 35, noiseM: 95,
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
    rustId: 'rainline_r18', magCapacity: 18, baseDamage: 32, noiseM: 82,
    readyForSwap: false,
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
    rustId: 'kiln_bell_k4', magCapacity: 4, baseDamage: 19, noiseM: 103,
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
    rustId: 'snowglass_s3', magCapacity: 3, baseDamage: 109, noiseM: 128,
    readyForSwap: false,
  },
  Ferryman: {
    id: 'Ferryman',
    icId: 'IC65',
    name: 'Ferryman',
    model: 'ic65_ferryman_f2',
    heroModel: 'ic65_ferryman_f2',
    hasDedicatedClips: false, // fire clip only; full reload clips pending
    clipPrefix: 'IC65_',
    clips: ['Fire'],
    muzzleSpeedMps: 720,
    sightHeightM: 0.052,
    zeroDistM: 40,
    rustId: 'ferryman_f2', magCapacity: 2, baseDamage: 8, noiseM: 52,
    readyForSwap: false,
  },
  S8: {
    id: 'S8', icId: 'IC11', name: 'S8 Breacher',
    model: 'art03_s8_breacher_rigged', heroModel: 'art03_s8_breacher_rigged',
    rustId: 's8_breacher', magCapacity: 8, baseDamage: 20, noiseM: 115,
    readyForSwap: false,
  },
  ServiceRifle: {
    id: 'ServiceRifle', icId: 'IC13', name: 'Service Rifle',
    model: 'art17_service_rifle_rigged', heroModel: 'art17_service_rifle_rigged',
    rustId: 'service_rifle', magCapacity: 5, baseDamage: 92, noiseM: 120,
    readyForSwap: false,
  },
  CoilCarbine: {
    id: 'CoilCarbine', icId: 'IC14', name: 'Coil Carbine',
    model: 'art17_coil_carbine_rigged', heroModel: 'art17_coil_carbine_rigged',
    rustId: 'coil_carbine', magCapacity: 24, baseDamage: 27, noiseM: 70,
    readyForSwap: false,
  },
  RescueBow: {
    id: 'RescueBow', icId: 'IC15', name: 'Rescue Bow',
    model: 'art17_rescue_bow_rigged', heroModel: 'art17_rescue_bow_rigged',
    rustId: 'rescue_bow', magCapacity: 1, baseDamage: 78, noiseM: 9,
    readyForSwap: false,
  },
  FlarePistol: {
    id: 'FlarePistol', icId: 'IC16', name: 'Flare Pistol',
    model: 'art17_flare_pistol_rigged', heroModel: 'art17_flare_pistol_rigged',
    rustId: 'flare_pistol', magCapacity: 1, baseDamage: 12, noiseM: 65,
    readyForSwap: false,
  },
  TramClerk: {
    id: 'TramClerk', icId: 'IC61', name: 'Tram Clerk T6',
    model: 'ic61_tram_clerk_t6', heroModel: 'ic61_tram_clerk_t6',
    rustId: 'tram_clerk_t6', magCapacity: 6, baseDamage: 48, noiseM: 68,
    readyForSwap: false,
  },
  P15: {
    id: 'P15',
    icId: 'IC12',
    name: 'P15 Service Pistol',
    model: 'art04_p15_sidearm_rigged',
    heroModel: 'art04_p15_sidearm_rigged',
    hasDedicatedClips: false,
    clipPrefix: 'ART04_P15_',
    clips: ['Fire','Reload_Tactical'],
    muzzleSpeedMps: 360,
    sightHeightM: 0.032,
    zeroDistM: 25,
    rustId: 'p15', magCapacity: 15, baseDamage: 28, noiseM: 55,
    readyForSwap: false,
  },
};

export function resolveWeaponProfile(weaponIdOrIc) {
  if (!weaponIdOrIc) return WEAPON_PROFILES.AR30;
  const raw = String(weaponIdOrIc);
  if (Object.hasOwn(WEAPON_PROFILES,raw)) return WEAPON_PROFILES[raw];
  return (
    Object.values(WEAPON_PROFILES).find(
      (p) => p.icId === raw || p.rustId === raw || p.id.toLowerCase() === raw.toLowerCase(),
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
