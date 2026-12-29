#!/usr/bin/env python3
"""Merge the four Rust-emitted district layout JSONs into the unified 8x6 km Karst Valley layout.

Single source of truth inputs:
  - games/zombie-survival/story-mode/data/districts_ab_layout.json
  - games/zombie-survival/story-mode/data/districts_cde_layout.json
  - games/zombie-survival/story-mode/data/districts_fgh_layout.json
  - games/zombie-survival/story-mode/data/districts_ijkl_layout.json
  - CROSS_DISTRICT_EDGES + GROUP_6_EXTRA_EDGES (18 crossings from src/valley/routes.rs)

Output:
  - games/zombie-survival/story-mode/data/karst_valley_layout.json
"""
from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DATA_DIR = ROOT / "games/zombie-survival/story-mode/data"
EXPORTS = ROOT / "blender/exports"
OUT_JSON = DATA_DIR / "karst_valley_layout.json"

# Matches build_districts_ab_map.py HOMES_PATTERN exactly so A/B homes stay canonical.
AB_HOMES_PATTERN = [
    ("01", "1", 90.0, -0.707, -0.707),
    ("02", "2", 140.0, 1.0, 0.0),
    ("03", "3", 110.0, 0.0, -1.0),
    ("04", "4", 180.0, -1.0, 0.0),
    ("05", "1", 130.0, 0.0, 1.0),
    ("06", "2", 160.0, 0.707, -0.707),
]

# All 18 cross-district edges from games/zombie-survival/story-mode/src/valley/routes.rs
CROSS_DISTRICT_EDGES = [
    ("I4", "J1", 2, "road", 8.0, "Clinic fence opened; new orange sign"),
    ("J2", "K1", 5, "service", 5.0, "Coal passage opened; new orange sign"),
    ("K2", "L1", 8, "rail", 6.0, "Freight gate opened; new orange sign"),
    ("L4", "H1", 12, "road", 8.0, "Raised bridge lowered"),
    ("H3", "G1", 14, "overhead", 3.5, "Rooftop cable walk"),
    ("G2", "F1", 15, "road", 7.0, "Hotel shutters opened"),
    ("F4", "E2", 17, "service", 5.0, "Survey trail; lower walk back after power loss"),
    ("E4", "A1", 18, "service", 5.0, "Dry shaft; lower walk back after power loss"),
    ("A4", "B1", 21, "service", 5.0, "High path; lower walk back after power loss"),
    ("B4", "C1", 23, "service", 5.0, "Firebreak; high hotel footpath replaces exposed mud at spill warning"),
    ("C4", "D1", 25, "road", 8.0, "Crest bridge"),
    ("D3", "H4", 26, "service", 4.5, "Penstock bypass"),
    ("G3", "F3", 30, "road", 7.0, "Witness route; both lanes open for return"),
    ("F3", "J4", 31, "road", 7.0, "Cart overpass; both lanes open for return"),
    ("J4", "K3", 31, "road", 7.0, "Cart overpass continuation; both lanes open for return"),
    ("I2", "E1", 34, "road", 7.0, "M34 relief bypass"),
    ("E1", "A3", 34, "service", 4.5, "Quarry lift"),
    ("G2", "K2", 32, "rail", 5.0, "Exchange freight link via trial train"),
]

DISTRICT_NAMES = {
    "A": "Crown Mine",
    "B": "Pine Line",
    "C": "Lake Vela",
    "D": "Spill Crown",
    "E": "Chalk Step",
    "F": "Civic Steps",
    "G": "Crosswire",
    "H": "East Works",
    "I": "West Road",
    "J": "Ration Row",
    "K": "Rail End",
    "L": "Reed Port",
}


def norm_rel_glb(rel: str) -> str:
    return rel if rel.startswith("blender/") else f"blender/exports/{rel}"


def district_bounds_m(code: str) -> list[float]:
    idx = {
        "A": (2, 0), "B": (2, 1), "C": (2, 2), "D": (2, 3),
        "E": (1, 0), "F": (1, 1), "G": (1, 2), "H": (1, 3),
        "I": (0, 0), "J": (0, 1), "K": (0, 2), "L": (0, 3),
    }
    row, col = idx[code]
    x0, y0 = col * 2000.0, row * 2000.0
    return [x0, y0, x0 + 2000.0, y0 + 2000.0]


def find_ab_home_glb(hid: str) -> str:
    matches = sorted((EXPORTS / "phase12_ab_assets/homes").glob(f"HOME_{hid}_*.glb"))
    if len(matches) != 1:
        raise FileNotFoundError(f"Expected 1 GLB for HOME_{hid}, found {matches}")
    return str(matches[0].relative_to(ROOT))


def find_anchor_glb(aid: str) -> str:
    # Phase 12 (A, B)
    if aid[0] in ("A", "B"):
        sub = f"district_{aid[0].lower()}"
        matches = sorted((EXPORTS / "phase12_ab_assets" / sub).glob(f"BLDG_{aid}_*.glb"))
        if len(matches) == 1:
            return str(matches[0].relative_to(ROOT))
    # Phase 13 (C, D, E)
    if aid[0] in ("C", "D", "E"):
        sub = f"district_{aid[0].lower()}"
        matches = sorted((EXPORTS / "phase13_cde_assets" / sub).glob(f"BLDG_{aid}_*.glb"))
        if len(matches) == 1:
            return str(matches[0].relative_to(ROOT))
    # Phase 14 (F, G, H)
    if aid[0] in ("F", "G", "H"):
        sub = f"district_{aid[0].lower()}"
        matches = sorted((EXPORTS / "phase14_fgh_assets" / sub).glob(f"BLDG_{aid}_*.glb"))
        if len(matches) == 1:
            return str(matches[0].relative_to(ROOT))
    # Phase 15 + Phase 07 (I, J, K, L)
    explicit = {
        "I1": "blender/exports/phase07_buildings/ART09_I1_WestRoad_Clinic.glb",
        "I2": "blender/exports/phase15_ijkl_assets/district_i/BLDG_I2_Sector_07_pad.glb",
        "I3": "blender/exports/phase07_buildings/ART12_I3_Blue_Laundry.glb",
        "I4": "blender/exports/phase07_buildings/ART11_I4_Deni_Cottage.glb",
        "I5": "blender/exports/phase07_buildings/ART13_I5_Garden_Pump.glb",
    }
    if aid in explicit:
        return explicit[aid]
    if aid[0] in ("J", "K", "L"):
        sub = f"district_{aid[0].lower()}"
        matches = sorted((EXPORTS / "phase15_ijkl_assets" / sub).glob(f"BLDG_{aid}_*.glb"))
        if len(matches) == 1:
            return str(matches[0].relative_to(ROOT))
    raise FileNotFoundError(f"No authored GLB found for anchor {aid}")


def main() -> None:
    ab = json.loads((DATA_DIR / "districts_ab_layout.json").read_text(encoding="utf-8"))
    cde = json.loads((DATA_DIR / "districts_cde_layout.json").read_text(encoding="utf-8"))
    fgh = json.loads((DATA_DIR / "districts_fgh_layout.json").read_text(encoding="utf-8"))
    ijkl = json.loads((DATA_DIR / "districts_ijkl_layout.json").read_text(encoding="utf-8"))

    anchors = []
    anchor_map = {}
    for src, grp in ((ab, "AB"), (cde, "CDE"), (fgh, "FGH"), (ijkl, "IJKL")):
        for a in src["anchors"]:
            aid = a["id"]
            if aid in anchor_map:
                raise ValueError(f"Duplicate anchor ID {aid}")
            glb = find_anchor_glb(aid)
            if not (ROOT / glb).exists():
                raise FileNotFoundError(f"Missing GLB on disk: {glb}")
            entry = {
                "id": aid,
                "district": aid[0],
                "group": grp,
                "name": a["name"],
                "east_m": float(a["east_m"]),
                "north_m": float(a["north_m"]),
                "elev_m": float(a["elev_m"]),
                "asset_status": a.get("asset_status", "RealGlbOnDisk"),
                "glb_rel_path": glb,
            }
            anchors.append(entry)
            anchor_map[aid] = entry

    # Homes: explicit 12 for A/B + 18 CDE + 18 FGH + 24 IJKL = 72
    homes = []
    home_ids = set()
    for d in ("A", "B"):
        for num, an, dist, ux, uy in AB_HOMES_PATTERN:
            hid = f"{d}{num}"
            anc = anchor_map[f"{d}{an}"]
            glb = find_ab_home_glb(hid)
            homes.append({
                "id": hid,
                "district": d,
                "group": "AB",
                "anchor": f"{d}{an}",
                "east_m": round(anc["east_m"] + ux * dist, 2),
                "north_m": round(anc["north_m"] + uy * dist, 2),
                "elev_m": anc["elev_m"],
                "glb_rel_path": glb,
                "readiness": "RealGlbOnDisk",
            })
            home_ids.add(hid)

    for src, grp in ((cde, "CDE"), (fgh, "FGH"), (ijkl, "IJKL")):
        for h in src["homes"]:
            hid = h["id"]
            if hid in home_ids:
                raise ValueError(f"Duplicate home ID {hid}")
            if "glb_rel_path" in h:
                glb = norm_rel_glb(h["glb_rel_path"])
            else:
                sub = "phase13_cde_assets/homes" if grp == "CDE" else "phase14_fgh_assets/homes"
                matches = sorted((EXPORTS / sub).glob(f"HOME_{hid}_*.glb"))
                if len(matches) != 1:
                    raise FileNotFoundError(f"Expected 1 GLB for HOME_{hid} in {sub}, found {matches}")
                glb = str(matches[0].relative_to(ROOT))
            if not (ROOT / glb).exists():
                raise FileNotFoundError(f"Missing home GLB on disk: {glb}")
            homes.append({
                "id": hid,
                "district": h.get("district", hid[0]),
                "group": grp,
                "anchor": h.get("anchor", ""),
                "east_m": float(h["east_m"]),
                "north_m": float(h["north_m"]),
                "elev_m": float(h.get("elev_m", 0.0)),
                "glb_rel_path": glb,
                "readiness": h.get("readiness", "RealGlbOnDisk"),
            })
            home_ids.add(hid)

    # Vehicles: 16 AB + 26 CDE + 25 FGH + 44 IJKL = 111
    vehicles = []
    veh_ids = set()
    standin_vehicles = []
    for src, grp in ((ab, "AB"), (cde, "CDE"), (fgh, "FGH"), (ijkl, "IJKL")):
        for v in src["vehicles"]:
            vid = v["id"]
            if vid in veh_ids:
                raise ValueError(f"Duplicate vehicle ID {vid}")
            glb = norm_rel_glb(v["glb_rel_path"])
            if not (ROOT / glb).exists():
                raise FileNotFoundError(f"Missing vehicle GLB on disk: {glb}")
            readiness = v.get("readiness", "RealGlbOnDisk")
            if readiness != "RealGlbOnDisk":
                standin_vehicles.append({"id": vid, "glb_rel_path": glb, "readiness": readiness})
            vehicles.append({
                "id": vid,
                "district": v.get("district", v.get("anchor", " ")[0]),
                "group": grp,
                "anchor": v.get("anchor", ""),
                "east_m": float(v["east_m"]),
                "north_m": float(v["north_m"]),
                "rot_rad": float(v.get("rot_rad", 0.0)),
                "glb_rel_path": glb,
                "drivable": bool(v.get("drivable", False)),
                "readiness": readiness,
            })
            veh_ids.add(vid)

    # Routes: all intra-district routes + all 18 cross-district edges
    routes = []
    for src, grp in ((ab, "AB"), (cde, "CDE"), (fgh, "FGH"), (ijkl, "IJKL")):
        for r in src["routes"]:
            routes.append({**r, "group": grp, "cross_district": False})

    cross_routes = []
    for a_id, b_id, mission, kind, width_m, evidence in CROSS_DISTRICT_EDGES:
        a = anchor_map[a_id]
        b = anchor_map[b_id]
        mx = 0.5 * (a["east_m"] + b["east_m"])
        my = 0.5 * (a["north_m"] + b["north_m"])
        mz = 0.5 * (a["elev_m"] + b["elev_m"])
        entry = {
            "id": f"CROSS_{a_id}_{b_id}",
            "from": a_id,
            "to": b_id,
            "kind": kind,
            "width_m": width_m,
            "unlock_mission": mission,
            "evidence": evidence,
            "cross_district": True,
            "group": "VALLEY",
            "points": [
                {"east_m": a["east_m"], "north_m": a["north_m"], "elev_m": a["elev_m"]},
                {"east_m": mx, "north_m": my, "elev_m": mz},
                {"east_m": b["east_m"], "north_m": b["north_m"], "elev_m": b["elev_m"]},
            ],
        }
        cross_routes.append(entry)
        routes.append(entry)

    encounters = []
    for src, grp in ((ab, "AB"), (cde, "CDE"), (fgh, "FGH"), (ijkl, "IJKL")):
        for e in src["encounters"]:
            encounters.append({**e, "group": grp})

    separated_crossings = []
    for src, grp in ((fgh, "FGH"), (ijkl, "IJKL")):
        for c in src.get("separated_crossings", []):
            separated_crossings.append({**c, "group": grp})

    districts = [
        {"id": code, "name": DISTRICT_NAMES[code], "bounds_m": district_bounds_m(code)}
        for code in "ABCDEFGHIJKL"
    ]

    # Extra hero structure (not in the 60 numbered anchors)
    extra_structures = [
        {
            "id": "BLDG_D_Arrival_Hut_8Lamps",
            "district": "D",
            "east_m": float(cde["arrival_hut_pos"][0]),
            "north_m": float(cde["arrival_hut_pos"][1]),
            "elev_m": float(cde["arrival_hut_pos"][2]),
            "glb_rel_path": "blender/exports/phase13_cde_assets/district_d/BLDG_D_Arrival_Hut_8Lamps.glb",
        }
    ]

    valley = {
        "name": "Karst Valley",
        "extent_m": [8000.0, 6000.0],
        "tile_size_m": 100,
        "expected_tiles": 4800,
        "cell_size_m": 250,
        "expected_cells": 768,
        "districts": districts,
        "anchors": anchors,
        "extra_structures": extra_structures,
        "homes": homes,
        "vehicles": vehicles,
        "standin_vehicles": standin_vehicles,
        "routes": routes,
        "cross_district_edges": cross_routes,
        "encounters": encounters,
        "separated_crossings": separated_crossings,
        "features": {
            "deer_pair": ab["deer_pair"],
            "lake_center_m": cde["lake_center_m"],
            "lake_radii_m": cde["lake_radii_m"],
            "lake_surface_m": cde["lake_surface_m"],
            "pool_full_m": cde["pool_full_m"],
            "pool_drained_m": cde["pool_drained_m"],
            "c1_trout_pos": cde["c1_trout_pos"],
            "e1_dog_pos": cde["e1_dog_pos"],
            "arrival_hut_pos": cde["arrival_hut_pos"],
            "f4_crow_pos": fgh["f4_crow_pos"],
            "h1_crow_pos": fgh["h1_crow_pos"],
            "k2_crow_pos": ijkl["k2_crow_pos"],
            "l4_eel_pos": ijkl["l4_eel_pos"],
        },
        "summary": {
            "districts": len(districts),
            "anchors": len(anchors),
            "bldg_objects": len(anchors) + len(extra_structures),
            "homes": len(homes),
            "vehicles": len(vehicles),
            "standin_vehicles": len(standin_vehicles),
            "routes": len(routes),
            "cross_district_edges": len(cross_routes),
            "encounters": len(encounters),
            "separated_crossings": len(separated_crossings),
        },
    }

    OUT_JSON.write_text(json.dumps(valley, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT_JSON.relative_to(ROOT)} | summary={json.dumps(valley['summary'])}")


if __name__ == "__main__":
    main()
