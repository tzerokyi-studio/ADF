"""Opt-in local provider I/O for Media color-grade recipes.

No decoder or camera profile inference: FFprobe/FFmpeg are existing providers.
All paths and profile declarations must be authorized by the caller.
"""
import argparse
import json
import struct
import tempfile
from pathlib import Path
from dataclasses import dataclass
from hashlib import sha256
from math import atan2, cos, sin, radians, degrees
from colorsys import rgb_to_hsv
from statistics import mean
from color_grade import SPACE, bake_cube, cube_grid
from color_grade_pipeline import apply_chain, chain_cube, resolve_recipe
from color_grade_fit import footage_shape, fit_frames, match_frames, measure


from frame_observation import _local, _run, sample_frames, select_indices, observe_video, source_digest


def region_stats(pixels, width, height, box):
    """Half-open pixel region and circular hue mean; no semantic classification."""
    x0,y0,x1,y1=box
    if len(pixels)!=width*height or not (0<=x0<x1<=width and 0<=y0<y1<=height):
        raise ValueError('invalid region/geometry')
    region=[pixels[y*width+x] for y in range(y0,y1) for x in range(x0,x1)]
    hsv=[rgb_to_hsv(*p) for p in region]
    a=sum(s*cos(radians(h*360)) for h,s,v in hsv)
    b=sum(s*sin(radians(h*360)) for h,s,v in hsv)
    return dict(box=list(box),metrics=measure(region),
                hue=degrees(atan2(b,a))%360 if abs(a)+abs(b)>1e-9 else None,
                saturation=mean(s for h,s,v in hsv),value=mean(v for h,s,v in hsv))


def conversion_cube(conversion, chain, *, input_space, conversion_output_space, size=33):
    """Bake an approved conversion LUT followed by the same correction chain.

    FFmpeg evaluates the conversion on a float RGB lattice; no homegrown LUT parser.
    Actual conversion calibration/identity and interpolation proof remain caller owned.
    """
    if not input_space or conversion_output_space!=SPACE:
        raise ValueError('explicit conversion input/output profiles required')
    if type(size)!=int or not 2<=size<=65:
        raise ValueError('invalid lattice size')
    lut=_local(conversion).read_bytes() if not isinstance(conversion, bytes) else conversion
    grid=list(cube_grid(size))
    n=len(grid)
    raw=b''.join(struct.pack('<%df'%n,*(p[c] for p in grid)) for c in (1,2,0))
    with tempfile.TemporaryDirectory() as d:
        Path(d,'conversion.cube').write_bytes(lut)
        out=_run(['ffmpeg','-v','error','-xerror','-f','rawvideo','-pixel_format','gbrpf32le',
                  '-video_size',f'{size*size}x{size}','-i','pipe:0','-vf',
                  'lut3d=conversion.cube:interp=tetrahedral','-frames:v','1',
                  '-pix_fmt','gbrpf32le','-f','rawvideo','pipe:1'],cwd=d,input=raw)
    if len(out)!=n*12:
        raise ValueError('incomplete conversion lattice')
    planes=struct.unpack('<%df'%(3*n),out)
    converted={p:(planes[2*n+i],planes[i],planes[n+i]) for i,p in enumerate(grid)}
    return bake_cube(lambda p:apply_chain(converted[p],chain),size=size)


@dataclass(frozen=True)
class PreparedLook:
    """Immutable shared output of LUT preparation, not a render verdict."""
    cube: bytes
    input_space: str
    output_space: str
    size: int
    model: str
    conversion_sha256: str | None = None

    @property
    def sha256(self):
        return sha256(self.cube).hexdigest()


def prepare_look(chain, *, space, size=33, conversion=None,
                 conversion_output_space=None):
    """Stable composition: accepted chain -> bake -> identity-bound look.

    The same returned bytes are consumed by export and preview. A previously
    accepted look can bypass this molecule and go to its existing consumer.
    """
    if conversion is None:
        if space!=SPACE:
            raise ValueError('established display profile required')
        cube=chain_cube(chain,size=size)
        conversion_hash=None
    else:
        raw=_local(conversion).read_bytes()
        conversion_hash=sha256(raw).hexdigest()
        cube=conversion_cube(raw,chain,input_space=space,
                             conversion_output_space=conversion_output_space,size=size)
    return PreparedLook(cube.encode('utf-8'),space,SPACE,size,'linear',conversion_hash)


def export_look(look, destination):
    """Write the prepared bytes to a new path; return actual identity."""
    with Path(destination).open('xb') as f:
        f.write(look.cube)
    return dict(path=str(destination),sha256=source_digest(destination))


def render_look(source, destination, look):
    """Apply the exact prepared bytes with the existing FFmpeg provider."""
    p=_local(source)
    dest=Path(destination).resolve()
    if dest.exists():
        raise FileExistsError(dest)
    with tempfile.TemporaryDirectory() as d:
        Path(d,'grade.cube').write_bytes(look.cube)
        _run(['ffmpeg','-v','error','-xerror','-n','-i',str(p),'-map','0:v:0',
              '-vf','lut3d=grade.cube:interp=tetrahedral','-frames:v','1',str(dest)],cwd=d)
    return dict(path=str(dest),look_sha256=look.sha256,output_sha256=source_digest(dest))


def main(argv=None):
    p=argparse.ArgumentParser(description=__doc__)
    sub=p.add_subparsers(dest='cmd',required=True)
    for name in ('analyze','fit','match','region'):
        a=sub.add_parser(name)
        a.add_argument('source')
        a.add_argument('--samples',type=int,default=12 if name in ('fit','match') else 1)
        a.add_argument('--space')
        if name in ('fit','match'):
            a.add_argument('--tolerances',required=True,help='JSON observed spread limits')
            a.add_argument('--max-new-endpoints',type=float,required=True)
            a.add_argument('--emit')
            a.add_argument('--size',type=int,default=33)
            if name=='fit':
                a.add_argument('--targets',required=True,help='JSON explicit target policy')
            else:
                a.add_argument('--reference',required=True)
                a.add_argument('--reference-space',required=True)
        if name=='region':
            a.add_argument('--box',required=True,type=int,nargs=4)
            a.add_argument('--width',required=True,type=int)
            a.add_argument('--height',required=True,type=int)
    for name in ('recipe','preview'):
        a=sub.add_parser(name)
        a.add_argument('recipe',nargs='+',help='name or name@strength')
        a.add_argument('--emit',required=True)
        a.add_argument('--space',required=True)
        a.add_argument('--size',type=int,default=33)
        a.add_argument('--conversion')
        a.add_argument('--conversion-output-space')
        if name=='preview':
            a.add_argument('--source',required=True)
    args=p.parse_args(argv)
    if args.cmd in ('recipe','preview'):
        chain=[]
        for spec in args.recipe:
            name,sep,strength=spec.partition('@')
            chain+=resolve_recipe(name,float(strength) if sep else 1.)
        if args.cmd=='preview':
            look=prepare_look(chain,space=args.space,size=args.size,conversion=args.conversion,
                              conversion_output_space=args.conversion_output_space)
            print(json.dumps(render_look(args.source,args.emit,look)))
        else:
            look=prepare_look(chain,space=args.space,size=args.size,conversion=args.conversion,
                              conversion_output_space=args.conversion_output_space)
            print(json.dumps(export_look(look,args.emit)))
        return 0
    kw={'width':args.width,'height':args.height} if args.cmd=='region' else {}
    obs=sample_frames(args.source,samples=args.samples,**kw)
    frames=obs.pop('frames')
    if args.cmd=='analyze':
        result={'measurements':[footage_shape(f,declared=args.space) for f in frames]}
    elif args.cmd=='region':
        result=region_stats(frames[0],*obs['geometry'],args.box)
    else:
        policy=dict(max_new_endpoints=args.max_new_endpoints,tolerances=json.loads(args.tolerances))
        if args.cmd=='fit':
            result=fit_frames(frames,space=args.space,targets=json.loads(args.targets),**policy)
        else:
            reference=sample_frames(args.reference,samples=1)
            ref=reference.pop('frames')[0]
            obs['reference']=reference
            result=match_frames(ref,frames,reference_space=args.reference_space,source_space=args.space,**policy)
        if args.emit and result['status'] in ('IMPROVED','IDENTITY'):
            look=prepare_look(result['chain'],space=args.space,size=args.size)
            result['export']=export_look(look,args.emit)
    print(json.dumps({'observation':obs,'result':result},indent=2))
    return 0


if __name__=='__main__':
    raise SystemExit(main())
