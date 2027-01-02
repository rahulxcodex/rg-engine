"""Rebuild both M22C staged tapes from the unchanged supervisor master.
Requires NumPy and FFmpeg with rubberband and libvorbis. Run generate-takes.py next.
"""
import csv
import hashlib
import json
import subprocess
from pathlib import Path

import numpy as np

archive = Path(__file__).resolve().parent / 'assets/audio/second-bell'
full = 'vo_m22c_supervisor_1260'
cut = 'vo_m22c_lev_1261'
rate = 48000


def ffmpeg(*args, pcm=None):
    return subprocess.check_output(['ffmpeg', '-v', 'error', *args], input=pcm)


def read(path, filters='anull'):
    raw = ffmpeg('-i', str(path), '-af', filters, '-ar', '48000', '-ac', '1', '-f', 'f32le', '-')
    return np.frombuffer(raw, '<f4').copy()


def measure(path):
    log = subprocess.run(['ffmpeg', '-nostats', '-i', str(path), '-af',
                          'loudnorm=I=-18:TP=-1:print_format=json', '-f', 'null', '-'],
                         check=True, capture_output=True, text=True).stderr
    stats = json.loads(log[log.rindex('{'):log.rindex('}') + 1])
    return float(stats['input_i']), float(stats['input_tp'])


# PocketSphinx word boundaries refined at the /r/ to /ae/ transition and
# the start of /f/. Keep the command at its original speed on both reels.
reel = np.zeros(9 * rate, dtype='<f4')
for start, end, at, tempo in [(0, 1.455, 0, 1), (1.455, 3.105, 2.12, .79),
                              (3.105, 4.52, 5.56, .79)]:
    filters = f'atrim=start={start}:end={end},asetpts=PTS-STARTPTS'
    if tempo != 1:
        filters += f',rubberband=tempo={tempo}:formant=preserved'
    part = read(archive / 'masters' / (full + '.wav'),
                filters + ',highpass=f=95,lowpass=f=6800')
    part[:240] *= np.linspace(0, 1, 240)
    part[-1440:] *= np.linspace(1, 0, 1440)
    part *= 10 ** ((-1.7 if start == 0 else 2.35) / 20)
    offset = round(at * rate)
    reel[offset:offset + len(part)] = part

# Keep the same transport noise through the edit. Feather the splice in
# the room tone alone so neither version has a digital click.
air = read(archive / 'staging/tape_air.ogg')
bed = np.resize(air, len(reel))
splice = rate * 3 // 2
resume = splice + 6 * rate
bed[resume:] = air[splice:2 * splice]
fade = np.linspace(0, 1, 2400)
bed[resume-2400:resume] *= 1 - fade
bed[resume-2400:resume] += air[splice-2400:splice] * fade
bed[:2400] *= fade
bed[-2400:] *= 1 - fade
reel += .22 * bed
short = np.concatenate((reel[:splice], reel[resume:]))
assert len(reel) - len(short) == 288000

manifest = archive / 'manifest.tsv'
with manifest.open(newline='') as stream:
    rows = list(csv.DictReader(stream, delimiter='\t'))
for name, audio, stop in [(full, reel, '7.500'), (cut, short, '1.500')]:
    path = archive / 'staging' / (name + '.ogg')
    ffmpeg('-y', '-f', 'f32le', '-ar', '48000', '-ac', '1', '-i', '-',
           '-c:a', 'libvorbis', '-q:a', '7', str(path), pcm=audio.tobytes())
    level, peak = measure(path)
    print(name, level, 'LUFS', peak, 'dBTP')
    decoded = read(path)
    assert len(decoded) == len(audio) and -20 <= level <= -16 and peak <= -1
    row = next(r for r in rows if r['id'] == name)
    row.update(source_audio='Piper LibriTTS-R B038 supervisor + tape_air (mix-m22.py)',
               activity_start='0.211', activity_end=stop, lufs_i=str(level),
               peak_dBFS=f'{20*np.log10(abs(decoded).max()):.2f}',
               sha256=hashlib.sha256(path.read_bytes()).hexdigest())
with manifest.open('w', newline='') as stream:
    writer = csv.DictWriter(stream, fieldnames=rows[0], delimiter='\t')
    writer.writeheader()
    writer.writerows(rows)
