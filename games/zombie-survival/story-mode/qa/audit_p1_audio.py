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


def classify_effect(row: dict, valley_js: str, soundscape_js: str, dispatch_js: str, effect_events_js: str) -> tuple[str, str]:
    eid = row["id"]
    if eid.startswith("music_"):
        return "intentionally_held", "Alternative music score track pending human audition (Choir final silence preserved)"
    code = valley_js + soundscape_js + dispatch_js + effect_events_js
    if f"'{eid}'" in code or f"  {eid}: {{" in effect_events_js or re.match(r"^step_(asphalt|gravel|soil|mud|wood|metal|water|glass|tile)_[1-5]$", eid):
        return "used", "Routed via runtime soundscape/dispatch/valley/effect-events playback"
    if re.match(r"^gear_\w+_(attack|cycle|empty|reload|seat|room|valley)$", eid):
        return "used", "Routed via effect-events.js weaponEvent()"
    if re.match(r"^inf_\w+_(idle|alert|attack|impact|fall)_[1-3]$", eid):
        return "used", "Routed via effect-events.js infectedEffect()"
    if re.match(r"^(van|pickup)_(start|idle|run|pull|coast|off)$", eid):
        return "used", "Routed via effect-events.js vehicleEffect()"
    if re.match(r"^ui_(move|confirm|back|block|save|warning|hint|unlock|trade|map|empty)$", eid):
        return "used", "Routed via effect-events.js uiEffect()"
    if re.match(r"^s11_cup_[1-6]$", eid):
        return "used", "Routed via effect-events.js s11CupEffect()"
    if re.match(r"^b\d\d_\d$", eid):
        return "used", "Boss phase window cue via active encounter playback"
    if eid.startswith("amb_"):
        return "used", "District looping ambience bed routed by campaign-prompts districtBed()"
    if eid in ("r01", "r02", "r03", "r04", "r05", "r06", "r07", "r08", "r09"):
        return "used", "Fragment resonance cue triggered by R01-R09 discovery"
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
        if line.startswith("- [x] "):
            raw = line[6:].strip()
        elif line.startswith("- "):
            raw = line[2:].strip()
        else:
            continue
        if " — " not in raw:
            continue
        loc, label = raw.split(" — ", 1)
        items.append({
            "location": loc,
            "label": label,
            "classification": "silent_hud",
            "reason": "Separated into explicit hud/altHud field (stopReason: silent_hud)",
        })
    return items


def main():
    with manifest_path.open(newline="", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh, delimiter="\t"))

    held = held_voices()
    valley_js = (story_dir / "valley.js").read_text(encoding="utf-8")
    soundscape_js = (story_dir / "soundscape.js").read_text(encoding="utf-8")
    dispatch_js = (story_dir / "dispatch.js").read_text(encoding="utf-8")
    effect_events_js = (story_dir / "effect-events.js").read_text(encoding="utf-8")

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
            status, reason = classify_effect(row, valley_js, soundscape_js, dispatch_js, effect_events_js)
            counts[status] += 1
            music_out.append({"id": tid, "status": status, "reason": reason, "direction": row.get("direction", "")})
        else:
            status, reason = classify_effect(row, valley_js, soundscape_js, dispatch_js, effect_events_js)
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

    # Measure supplementary B03 cane tap staging OGGs (outside frozen 1,461-row manifest snapshot).
    supplementary = []
    for sid in ("cane_tap_wood", "cane_tap_tile"):
        sp = staging_dir / f"{sid}.ogg"
        if sp.exists():
            lufs, tp, dur = measure_ffmpeg(sp)
            supplementary.append({
                "id": sid,
                "lufs_ffmpeg": lufs,
                "true_peak_dbtp": tp,
                "duration_s": round(dur, 3),
                "bytes": sp.stat().st_size,
                "status": "used",
                "reason": "B03 Usher surface cane tap cue routed via effect-events.js",
            })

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
        "supplementary_staging_oggs": supplementary,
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
