#!/usr/bin/env bash
set -euo pipefail
mkdir -p public
ffmpeg -nostdin -v error -y \
 -f lavfi -i 'color=red:s=96x64:r=10:d=0.5' -f lavfi -i 'color=lime:s=96x64:r=10:d=0.5' \
 -f lavfi -i 'color=blue:s=96x64:r=10:d=0.5' -f lavfi -i 'color=yellow:s=96x64:r=10:d=0.5' \
 -filter_complex '[0:v][1:v][2:v][3:v]concat=n=4:v=1:a=0,format=rgb24,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p[v]' -map '[v]' -c:v libx264 -pix_fmt yuv420p -g 5 -fps_mode passthrough -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv 'public/clip #&.mp4'
ffmpeg -nostdin -v error -y -f lavfi -i 'sine=frequency=440:sample_rate=48000:duration=2' -c:a pcm_s16le public/tone.wav
ffmpeg -nostdin -v error -y -i public/tone.wav -af 'asetrate=96000,aresample=48000,atempo=0.5,atrim=end_sample=48000,asetpts=PTS-STARTPTS' -c:a pcm_s16le public/pitch-exact.wav
ffmpeg -nostdin -v error -y \
 -f lavfi -i 'color=red:s=32x32:r=10:d=0.1' -f lavfi -i 'color=lime:s=32x32:r=10:d=0.2' \
 -f lavfi -i 'color=blue:s=32x32:r=10:d=0.1' \
 -filter_complex '[0:v][1:v][2:v]concat=n=3:v=1:a=0,settb=1/100,setpts=N*10,split[a][b];[a]palettegen[p];[b][p]paletteuse[v]' -map '[v]' -fps_mode passthrough -final_delay 10 public/anim.gif
ffprobe -v error -show_entries frame=pts_time,duration_time -of csv=p=0 public/anim.gif

python3 - <<'PY'
import subprocess,json
from fractions import Fraction
j=json.loads(subprocess.check_output(['ffprobe','-v','error','-show_frames','-of','json','public/anim.gif']))
assert len(j['frames'])==4
assert [Fraction(f['pts_time']) for f in j['frames']]==[Fraction(i,10) for i in range(4)]
assert all(Fraction(f.get('duration_time',f.get('pkt_duration_time')))==Fraction(1,10) for f in j['frames'])
PY

font="$(fc-match -f '%{file}' sans-serif 2>/dev/null || true)"
case "$font" in *.ttf|*.otf) ;; *) font="" ;; esac
if [ ! -r "$font" ]; then font="$(find /usr/share/fonts -type f \( -iname '*.ttf' -o -iname '*.otf' \) -print -quit 2>/dev/null || true)"; fi
if [ -r "$font" ]; then
  ext="$(printf '%s' "$font" | sed 's/.*\.//')"
  cp "$font" "public/fixture-font.$ext"
  printf '%s\n' "fixture-font.$ext" > font-file.txt
fi
ffmpeg -nostdin -v error -y -f lavfi -i 'color=lime:s=16x16:r=1:d=1' -frames:v 1 -threads 1 'public/logo #&.png'
