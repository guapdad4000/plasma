#!/usr/bin/env python3
"""Validate both complete picture streams, compare in delivered YUV and verify audio."""
from pathlib import Path
import hashlib
import json
import math
import re
import statistics
import subprocess
import sys

root = Path(__file__).resolve().parent.parent
out = Path(sys.argv[1] if len(sys.argv) > 1 else root / 'build/metrics')
out.mkdir(parents=True, exist_ok=True)
sources = [root / 'Review' / f'{name}.mp4' for name in ['Prisma', 'Plasma']]
summary = {}
audio = []
for path in sources:
    data = json.loads(subprocess.check_output(['ffprobe', '-v', 'error', '-show_entries',
        'stream=codec_name,profile,width,height,pix_fmt,color_range,color_space,avg_frame_rate,duration,nb_frames,sample_rate,channels',
        '-of', 'json', path]))
    pic, snd = data['streams']
    assert (pic['width'], pic['height'], pic['nb_frames'], pic['avg_frame_rate']) == (1920, 1080, '804', '24/1')
    assert pic['duration'] == snd['duration'] == '33.500000'
    assert (snd['channels'], snd['sample_rate']) == (2, '48000')
    pcm = subprocess.check_output(['ffmpeg', '-nostdin', '-v', 'error', '-xerror', '-i', path,
        '-map', '0:a', '-c:a', 'pcm_s16le', '-f', 's16le', '-'])
    audio.append(hashlib.sha256(pcm).hexdigest())
    summary[path.stem] = {'streams': data['streams'], 's16le_sha256': audio[-1],
                          'mp4_sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
assert audio[0] == audio[1]
subprocess.run(['ffmpeg', '-nostdin', '-v', 'error', '-xerror', '-filter_complex_threads', '3',
    '-threads', '4', '-i', sources[0], '-threads', '4', '-i', sources[1], '-filter_complex',
    '[0:v]split=2[a][b];[1:v]split=2[c][d];[a][c]ssim=stats_file=similarity.log:shortest=1[s];'
    '[b][d]psnr=stats_file=psnr.log:stats_version=2:shortest=1[p]',
    '-map', '[p]', '-map', '[s]', '-an', '-f', 'null', '-'], cwd=out, check=True)
sim = [float(v) for v in re.findall(r'All:([0-9.]+)', (out / 'similarity.log').read_text())]
mse = [float(v) for v in re.findall(r'mse_avg:([0-9.]+)', (out / 'psnr.log').read_text())]
assert len(sim) == len(mse) == 804
for a, b in [(0, 804), (0, 216), (216, 804), (216, 357), (357, 612), (612, 804)]:
    section = sim[a:b]
    avg = statistics.mean(mse[a:b])
    summary[f'{a}-{b-1}'] = {'mean_SSIM': round(statistics.mean(section), 6),
        'lowest_SSIM': min(section), 'frame': a + section.index(min(section)),
        'PSNR_dB': round(10 * math.log10(255**2 / avg), 3) if avg else None}
(out / 'picture.json').write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps({k:v for k,v in summary.items() if '-' in k}, indent=2))
