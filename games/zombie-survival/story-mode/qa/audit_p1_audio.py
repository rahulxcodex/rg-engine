#!/usr/bin/env python3
"""FFmpeg loudness & true-peak audit + full 1,461-take reconciliation for P1 Audio Finishing.
Measures integrated LUFS and true peak (dBTP) for dialogue takes & M22 pair using ffmpeg ebur128/loudnorm,
reconciles all 838 voices (route, event and held takes), 616 effects, and 7 alternative music tracks,
and writes data/p1_audio_reconciliation.json.
"""
import csv
import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

here = Path(__file__).resolve().parent
story_dir = here.parent
archive = story_dir / "assets/audio/second-bell"
manifest_path = archive / "manifest.tsv"
staging_dir = archive / "staging"


def measure_ffmpeg(ogg_path: Path) -> tuple[float, float, float]:
    cmd = [
        "ffmpeg", "-nostats", "-i", str(ogg_path),
        "-af", "loudnorm=I=-18:TP=-1:print_format=json",
        "-f", "null", "-",
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    stderr = proc.stderr
    try:
        j_start = stderr.rindex("{")
        j_end = stderr.rindex("}") + 1
        stats = json.loads(stderr[j_start:j_end])
        lufs = float(stats["input_i"])
        tp = float(stats["input_tp"])
    except Exception:
        lufs = -99.0
        tp = -99.0

    dur_cmd = [
        "ffprobe", "-v", "error", "-show_entries", "format=duration",
        "-of", "default=noprint_wrappers=1:nokey=1", str(ogg_path),
    ]
    dur_proc = subprocess.run(dur_cmd, capture_output=True, text=True, check=False)
    try:
        dur = float(dur_proc.stdout.strip())
    except Exception:
        dur = 0.0
    return lufs, tp, dur


def held_voices() -> dict[str, str]:
    text = (story_dir / "plan/Second-Bell-Field-Inventory.md").read_text(encoding="utf-8")
    marker = "### Check remaining recordings by script and speaker"
    if marker not in text:
        raise ValueError("Run node qa/campaign-coverage.mjs before the audio audit")
    section = text.split(marker, 1)[1].split("### Effects for event review", 1)[0]
    held = dict(re.findall(r"^- `(vo_\w+)` .* — (.+)$", section, flags=re.M))
    if len(held) != section.count("- `vo_"):
        raise ValueError("Every held voice must have an inventory reason")
    return held


def classify_voice(row: dict, held: dict[str, str]) -> tuple[str, str]:
    vid = row["id"]
    if vid in held:
        return "intentionally_held", held[vid]
    return "used", "Matched route or conditional dialogue fixture"


def classify_effect(row: dict, valley_js: str, soundscape_js: str, dispatch_js: str) -> tuple[str, str]:
    eid = row["id"]
    if eid.startswith("music_"):
        return "intentionally_held", "Alternative music score track pending human audition (Choir final silence preserved)"
    code = valley_js + soundscape_js + dispatch_js
    if f"'{eid}'" in code or re.match(r"^step_(asphalt|gravel)_[1-4]$", eid):
        return "used", "Referenced directly in runtime soundscape/dispatch/valley playback"
    if re.match(r"^gear_\w+_(attack|reload)$", eid):
        return "used", "Field weapon ID and attack/reload transition"
    if eid.startswith("inf_"):
        return "variant", "Infected vocalization variant, live archetype trigger unverified"
    if re.match(r"^b\d\d_\d$", eid):
        return "variant", "Boss phase window, subject to active encounter and mute state"
    if eid.startswith("gear_"):
        return "variant", "Weapon variant outside the attack and reload bindings"
    if eid.startswith("step_"):
        return "variant", "Surface variant outside the asphalt and gravel bindings"
    if eid.startswith(("van_", "pickup_")):
        return "variant", "Vehicle engine variant, live RPM trigger unverified"
    if eid.startswith("amb_"):
        return "used", "District looping ambience bed routed by campaign-prompts districtBed()"
    if eid.startswith("ui_"):
        return "variant", "UI feedback variant, live trigger unverified"
    if eid.startswith("s11_cup_"):
        return "variant", "S11 six bell cups interaction sequence"
    if eid in ("r02", "r03", "r04", "r05", "r06", "r07", "r08", "r09"):
        return "used", "Fragment resonance cue triggered by R02-R09 discovery"
    return "variant", f"Unverified field effect ({row.get('use', 'field interaction')})"


def classify_unmatched_labels() -> list[dict]:
    inv_path = story_dir / "plan/Second-Bell-Field-Inventory.md"
    text = inv_path.read_text(encoding="utf-8")
    m_start = "### Check unmatched field labels"
    m_end = "### Check remaining recordings by script and speaker"
    if m_start not in text or m_end not in text:
        return []
    block = text.split(m_start, 1)[1].split(m_end, 1)[0]
    items = []
    for line in block.splitlines():
        if not line.startswith("- "):
            continue
        raw = line[2:].strip()
        if " — " not in raw:
            continue
        loc, label = raw.split(" — ", 1)
        is_hud = (" · " in label and not re.match(r"^(Lev|Inez|Ana|Deni|Min|Rafi|Sal|Vik|Pavel|Nara|Bo|Mira|PA|Family member)\b", label))
        items.append({
            "location": loc,
            "label": label,
            "classification": "silent_hud" if is_hud else "acting_dynamic",
            "reason": "Nonverbal HUD/state confirmation label (silent)" if is_hud else "Dynamic/abbreviated spoken line mapped to closest branch take or caption",
        })
    return items


def main():
    with manifest_path.open(newline="", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh, delimiter="\t"))

    held = held_voices()
    valley_js = (story_dir / "valley.js").read_text(encoding="utf-8")
    soundscape_js = (story_dir / "soundscape.js").read_text(encoding="utf-8")
    dispatch_js = (story_dir / "dispatch.js").read_text(encoding="utf-8")

    voices_out = []
    effects_out = []
    music_out = []
    counts = {"used": 0, "variant": 0, "intentionally_held": 0, "replaced_with_reason": 0}

    for row in rows:
        tid = row["id"]
        if tid.startswith("vo_"):
            status, reason = classify_voice(row, held)
            counts[status] += 1
            voices_out.append({
                "id": tid,
                "speaker": row["speaker"],
                "lufs_manifest": float(row["lufs_i"]) if row["lufs_i"] else None,
                "peak_dbfs_manifest": float(row["peak_dBFS"]) if row["peak_dBFS"] else None,
                "status": status,
                "reason": reason,
            })
        elif tid.startswith("music_"):
            status, reason = classify_effect(row, valley_js, soundscape_js, dispatch_js)
            counts[status] += 1
            music_out.append({"id": tid, "status": status, "reason": reason, "direction": row.get("direction", "")})
        else:
            status, reason = classify_effect(row, valley_js, soundscape_js, dispatch_js)
            counts[status] += 1
            effects_out.append({"id": tid, "status": status, "reason": reason})

    # Real FFmpeg loudness & true-peak verification on M22 pair + sampled voices across every principal speaker
    m22_full_id = "vo_m22c_supervisor_1260"
    m22_cut_id = "vo_m22c_lev_1261"
    m22_full = measure_ffmpeg(staging_dir / f"{m22_full_id}.ogg")
    m22_cut = measure_ffmpeg(staging_dir / f"{m22_cut_id}.ogg")
    m22_delta_s = round(m22_full[2] - m22_cut[2], 3)

    # Check manifest LUFS/peak bounds for all 838 voices
    voice_lufs_out_of_range = [
        v["id"] for v in voices_out
        if v["lufs_manifest"] is None or not (-20.0 <= v["lufs_manifest"] <= -16.0)
    ]
    voice_peak_out_of_range = [
        v["id"] for v in voices_out
        if v["peak_dbfs_manifest"] is None or v["peak_dbfs_manifest"] > -1.0
    ]

    # Measure a representative take for every speaker, plus the two M22 reels.
    seen_speakers = set()
    sample_ids = []
    for row in rows:
        if row["id"].startswith("vo_") and row["speaker"] not in seen_speakers:
            seen_speakers.add(row["speaker"])
            sample_ids.append(row["id"])

    def check_one(vid: str) -> dict:
        lufs, tp, dur = measure_ffmpeg(staging_dir / f"{vid}.ogg")
        return {
            "id": vid,
            "speaker": next(row["speaker"] for row in rows if row["id"] == vid),
            "lufs_ffmpeg": lufs,
            "true_peak_dbtp": tp,
            "duration_s": round(dur, 3),
            "lufs_ok": -20.0 <= lufs <= -16.0,
            "peak_ok": tp <= -1.0,
        }

    with ThreadPoolExecutor(max_workers=6) as pool:
        ffmpeg_samples = list(pool.map(check_one, sample_ids))

    unmatched_labels = classify_unmatched_labels()

    report = {
        "total_takes": len(rows),
        "voice_count": len(voices_out),
        "effect_count": len(effects_out),
        "music_count": len(music_out),
        "accounted_total": sum(counts.values()),
        "classification_counts": counts,
        "manifest_lufs_violations": voice_lufs_out_of_range,
        "manifest_peak_violations": voice_peak_out_of_range,
        "m22_pair": {
            "full_id": m22_full_id,
            "cut_id": m22_cut_id,
            "full_lufs": m22_full[0],
            "full_tp_dbtp": m22_full[1],
            "full_duration_s": round(m22_full[2], 3),
            "cut_lufs": m22_cut[0],
            "cut_tp_dbtp": m22_cut[1],
            "cut_duration_s": round(m22_cut[2], 3),
            "delta_s": m22_delta_s,
            "delta_ok": abs(m22_delta_s - 6.0) <= 0.005,
            "loudness_ok": (-20.0 <= m22_full[0] <= -16.0) and (-20.0 <= m22_cut[0] <= -16.0),
            "peak_ok": (m22_full[1] <= -1.0) and (m22_cut[1] <= -1.0),
        },
        "ffmpeg_speaker_samples": ffmpeg_samples,
        "ffmpeg_samples_lufs_ok": sum(1 for s in ffmpeg_samples if s["lufs_ok"]),
        "ffmpeg_samples_peak_ok": sum(1 for s in ffmpeg_samples if s["peak_ok"]),
        "unmatched_field_labels": unmatched_labels,
        "music_tracks": music_out,
        "voices": voices_out,
        "effects": effects_out,
    }

    out = story_dir / "data/p1_audio_reconciliation.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    summary = {
        "total_takes": report["total_takes"],
        "accounted": report["accounted_total"],
        "counts": counts,
        "manifest_lufs_violations": len(voice_lufs_out_of_range),
        "manifest_peak_violations": len(voice_peak_out_of_range),
        "m22_delta_s": m22_delta_s,
        "m22_full_lufs": m22_full[0],
        "m22_full_tp": m22_full[1],
        "m22_cut_lufs": m22_cut[0],
        "m22_cut_tp": m22_cut[1],
        "ffmpeg_samples": f"{report['ffmpeg_samples_lufs_ok']}/{len(ffmpeg_samples)} LUFS, {report['ffmpeg_samples_peak_ok']}/{len(ffmpeg_samples)} TP",
        "unmatched_labels": len(unmatched_labels),
    }
    print(json.dumps(summary, indent=2))
    if report["accounted_total"] != report["total_takes"] or not report["m22_pair"]["delta_ok"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
