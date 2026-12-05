"""Independent synthetic source observations for remaining media contracts."""
import json
import struct
import subprocess
import zlib
from fractions import Fraction
from pathlib import Path
from animation import AnimationClock

def ff(*args):
    return subprocess.check_output(['ffmpeg','-nostdin','-v','error','-y',*map(str,args)])

def probe(path,*args):
    return json.loads(subprocess.check_output(['ffprobe','-v','error',*args,'-of','json',str(path)]))

def pixels(path,fmt='rgb24',stream='0:v:0'):
    return ff('-i',path,'-map',stream,'-pix_fmt',fmt,'-fps_mode','passthrough','-threads','1','-f','rawvideo','-')

def audio(path,track):
    return ff('-i',path,'-map',f'0:a:{track}','-ac','1','-ar','48000','-f','s16le','-')

def png(path,color):
    def chunk(t,data):
        return struct.pack('>I',len(data))+t+data+struct.pack('>I',zlib.crc32(t+data)&0xffffffff)
    rows=b''.join(b'\0'+bytes(color)*16+bytes((0,0,0,0))*16 for _ in range(16))
    path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',32,16,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(rows))+chunk(b'IEND',b''))

def main():
    p=Path('public')
    p.mkdir(exist_ok=True)
    ff('-f','lavfi','-i','nullsrc=s=64x32:r=10:d=0.6,geq=lum=40+N*20:cb=128:cr=128',
       '-vf',"setpts='if(lt(N,3),N,N+2)',setsar=2/1",'-fps_mode','passthrough','-c:v','libx264','-pix_fmt','yuv420p',p/'vfr.mp4')
    ff('-display_rotation','90','-i',p/'vfr.mp4','-c','copy',p/'rot.mp4')
    m=probe(p/'rot.mp4','-show_streams','-show_frames')
    s=m['streams'][0]
    assert (s['width'],s['height'],s['sample_aspect_ratio'])==(64,32,'2:1')
    assert any(x.get('rotation')==90 for x in s['side_data_list'])
    assert [Fraction(f['pts_time']) for f in m['frames']]==[Fraction(i,10) for i in (0,1,2,5,6,7)]
    assert len(pixels(p/'rot.mp4'))==6*64*32*3
    ff('-i',p/'rot.mp4','-map','0:v:0','-c','copy','rot-copy.mp4')
    q=probe('rot-copy.mp4','-show_streams','-show_frames')
    assert [Fraction(f['pts_time']) for f in q['frames']]==[Fraction(f['pts_time']) for f in m['frames']]
    assert q['streams'][0]['sample_aspect_ratio']=='2:1'
    assert any(x.get('rotation')==90 for x in q['streams'][0]['side_data_list'])
    assert pixels('rot-copy.mp4')==pixels(p/'rot.mp4')
    print('ADF_RESIDUAL_PASS=vfr-rotation-sar-preserving-copy')
    ff('-f','lavfi','-i','testsrc2=s=64x32:r=10:d=0.4','-vf','format=yuv420p10le',
       '-c:v','libx265','-x265-params','pools=1:frame-threads=1:log-level=error:colorprim=bt2020:transfer=smpte2084:colormatrix=bt2020nc',
       '-color_primaries','bt2020','-color_trc','smpte2084','-colorspace','bt2020nc',p/'hdr.mp4')
    ff('-i',p/'hdr.mp4','-map','0:v:0','-c','copy','hdr-copy.mp4')
    for f in (p/'hdr.mp4',Path('hdr-copy.mp4')):
        x=probe(f,'-show_streams')['streams'][0]
        assert (x['codec_name'],x['pix_fmt'],x['color_primaries'],x['color_transfer'],x['color_space'])==('hevc','yuv420p10le','bt2020','smpte2084','bt2020nc')
    a=pixels(p/'hdr.mp4','yuv420p10le')
    assert len(a)==4*64*32*3 and a==pixels('hdr-copy.mp4','yuv420p10le')
    print('ADF_RESIDUAL_PASS=hevc-main10-pq-preserving-copy')
    ff('-i',p/'clip #&.mp4','-f','lavfi','-i','sine=frequency=330:sample_rate=48000:duration=2',
       '-f','lavfi','-i','sine=frequency=660:sample_rate=48000:duration=2',
       '-map','0:v:0','-map','1:a:0','-map','2:a:0','-c:v','copy','-c:a','aac',
       '-disposition:a:0','0','-disposition:a:1','default',p/'tracks.mp4')
    t=probe(p/'tracks.mp4','-show_streams')['streams']
    assert len(t)==3 and not t[1]['disposition']['default'] and t[2]['disposition']['default']
    ff('-i',p/'tracks.mp4','-map','0:a:1','-c','copy','selected.m4a')
    assert audio('selected.m4a',0)==audio(p/'tracks.mp4',1)!=audio(p/'tracks.mp4',0)
    print('ADF_RESIDUAL_PASS=explicit-multitrack-selection')
    for i,c in enumerate(((255,0,0,255),(0,255,0,128),(0,0,255,255))):
        png(p/f'alpha-{i}.png',c)
    ff('-framerate','10','-i',p/'alpha-%d.png','-vf',"setpts='if(eq(N,2),3,N)'",
       '-fps_mode','passthrough','-c:v','apng','-plays','0','-final_delay','1/10',p/'alpha.apng')
    (p/'alpha-animated.png').write_bytes((p/'alpha.apng').read_bytes())
    j=probe(p/'alpha.apng','-show_frames')
    d=[Fraction(f.get('duration_time',f.get('pkt_duration_time'))) for f in j['frames']]
    assert d==[Fraction(1,10),Fraction(1,5),Fraction(1,10)],d
    clock=AnimationClock.from_durations(d)
    expected=[0,1,1,2,0,1,1,2]
    indices=[clock.sample(i,10)[0] for i in range(8)]
    assert indices==expected
    raw=pixels(p/'alpha.apng','rgba')
    assert len(raw)==3*32*16*4
    for i,expected_pixel in enumerate(((255,0,0,255),(0,255,0,128),(0,0,255,255))):
        assert tuple(raw[i*32*16*4:i*32*16*4+4])==expected_pixel
        assert raw[(i*32*16+20)*4+3]==0
        ff('-f','rawvideo','-pixel_format','rgba','-video_size','32x16','-i',str(write_frame(raw,i)),
           '-frames:v','1','-threads','1',p/f'decoded-{i}.png')
    Path('animation-indices.json').write_text(json.dumps(indices))
    print('ADF_RESIDUAL_PASS=apng-alpha-variable-duration-clock')
    ff('-framerate','10','-i',p/'alpha-%d.png','-c:v','libwebp_anim','-lossless','1','-loop','0',p/'alpha.webp')
    ff('-framerate','10','-i',p/'alpha-%d.png','-vf','format=yuv444p','-c:v','libaom-av1',
       '-cpu-used','8','-crf','0','-still-picture','0','-f','avif',p/'alpha.avif')

def write_frame(raw,i):
    file=Path(f'frame-{i}.rgba')
    file.write_bytes(raw[i*32*16*4:(i+1)*32*16*4])
    return file

if __name__=='__main__':
    main()
