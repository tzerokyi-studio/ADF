"""Small sample-addressed, offline procedural sound owner candidate.

Returns mono samples for an authored event. No automatic provider install,
external sample fetching, hidden clock, normalization or master loudness claim.
"""
import math
import random
import bisect
import wave
import struct
from pathlib import Path
from dataclasses import dataclass

TAU = 2 * math.pi
KINDS = ("click", "wood", "metal", "glass", "paper", "impact", "whoosh", "pluck", "chip", "footstep", "creak", "crash", "pop", "beep", "rumble", "ignition", "roar", "heartbeat")


@dataclass(frozen=True)
class SoundEvent:
    start: int
    length: int
    kind: str
    seed: int
    hz: float = 440.0
    gain: float = 0.25
    pan: float = 0.0


def samples(event, rate):
    if (type(rate) is not int or rate < 8000 or type(event.start) is not int
            or event.start < 0 or type(event.length) is not int or event.length < 1
            or event.length > rate*30 or type(event.seed) is not int or event.kind not in KINDS
            or not 20 <= event.hz < rate/4 or not 0 <= event.gain <= 1
            or not -1 <= event.pan <= 1):
        raise ValueError("invalid bounded sound event")
    rng = random.Random(event.seed)
    n = event.length
    out = []
    low = 0.0
    period = max(2, round(rate/event.hz - 0.5))
    ring = [rng.uniform(-1, 1) for _ in range(period)] if event.kind == "pluck" else []
    for i in range(n):
        t = i/rate
        p = i/max(1, n-1)
        white = rng.uniform(-1, 1)
        low += 0.08*(white-low)
        high = white-low
        f = event.hz
        if event.kind == "click":
            v = high*math.exp(-t*190) + .3*math.sin(TAU*f*t)*math.exp(-t*120)
        elif event.kind == "wood":
            v = (.7*math.sin(TAU*f*t) + .3*math.sin(TAU*f*2.15*t))*math.exp(-t*27) + .1*high*math.exp(-t*100)
        elif event.kind in ("metal", "glass"):
            ratios = (1, 2.76, 5.4) if event.kind == "metal" else (1, 2.32, 4.1)
            v = sum(math.sin(TAU*f*k*t)*math.exp(-t*(4+j*5))/(j+1) for j,k in enumerate(ratios) if f*k < rate/2)
        elif event.kind == "paper":
            v = high*(.3+.7*math.sin(7*math.pi*p)**2)*math.sin(math.pi*p)
        elif event.kind == "impact":
            v = math.sin(TAU*f*(t-.35*t*t/max(.01,n/rate)))*math.exp(-t*12) + .5*low*math.exp(-t*25)
        elif event.kind == "whoosh":
            v = (low*(1-p) + high*p)*math.sin(math.pi*p)**2
        elif event.kind == "footstep":
            v = (.8*low+.3*high)*math.exp(-t*18)*(1+.35*math.sin(TAU*19*t))
        elif event.kind == "creak":
            v = math.sin(TAU*f*t+2*math.sin(TAU*7*t))*(.3+.7*math.sin(math.pi*p))*.6
        elif event.kind == "crash":
            v = (.7*high+.3*low)*math.exp(-t*6)
        elif event.kind == "pop":
            v = math.sin(TAU*f*(t+t*t/max(.01,n/rate)))*math.exp(-t*35)
        elif event.kind == "beep":
            v = math.sin(TAU*f*t)*.6
        elif event.kind == "rumble":
            v = low*math.sin(math.pi*p)
        elif event.kind == "ignition":
            v = (.7*low+.4*high)*math.exp(-t*4)
        elif event.kind == "roar":
            v = (.9*low+.2*high)*min(1,p*8,(1-p)*5)
        elif event.kind == "heartbeat":
            u = t-.19
            v = math.sin(TAU*f*t)*math.exp(-t*30)
            if u>=0:
                v += .7*math.sin(TAU*f*.9*u)*math.exp(-u*35)
        elif event.kind == "chip":
            v = (1 if math.sin(TAU*f*t) >= 0 else -1)*.45*math.exp(-t*4)
        else:
            k = i % period
            v = ring[k]
            ring[k] = .497*(v+ring[(k+1)%period])
        fade = min(1.0, i/max(1, rate*.002), (n-1-i)/max(1, rate*.008))
        out.append(max(-1.0, min(1.0, v*.65))*max(0.0, fade))
    return out


@dataclass(frozen=True)
class PCM16Cue:
    """Accepted mono PCM16 LE samples on the explicit output sample clock."""
    start: int
    rate: int
    pcm: bytes
    gain: float = 1.0
    pan: float = 0.0

    def __post_init__(self):
        if (type(self.start) is not int or self.start < 0
                or type(self.rate) is not int or self.rate < 8000
                or not isinstance(self.pcm, bytes) or not self.pcm or len(self.pcm) % 2
                or not 0 <= self.gain <= 1 or not -1 <= self.pan <= 1):
            raise ValueError("invalid mono PCM cue")

    @property
    def length(self):
        return len(self.pcm) // 2

    def normalized(self):
        return [max(-1., v / 32767.) for (v,) in struct.iter_unpack("<h", self.pcm)]


def mix_events(events, rate, length):
    """Exact stereo mix of procedural events or approved mono PCM cues.
    Reject off-clock inputs and out-of-bounds tails; no silent clipping.
    """
    if type(length) is not int or length <= 0 or type(rate) is not int or rate < 8000:
        raise ValueError("invalid mix extent")
    left, right = [0.0]*length, [0.0]*length
    for e in events:
        if e.start+e.length > length:
            raise ValueError("sound event exceeds accepted mix")
        if isinstance(e, PCM16Cue):
            if e.rate != rate:
                raise ValueError("PCM cue rate differs from mix; prepare explicitly")
            signal = e.normalized()
        else:
            signal = samples(e, rate)
        place_mono(left, right, signal, e.start, e.gain, e.pan)
    peak = max(max(map(abs,left)), max(map(abs,right)))
    if peak > 1:
        raise ValueError("mix exceeds full scale; approve revised gain or existing mix/master route")
    return left, right

@dataclass(frozen=True)
class StringTone:
    length: int
    seed: int
    hz: float = 220.0
    decay: float = 1.4
    damping: float = 0.2
    pluck_position: float = 0.22
    vibrato_hz: float = 0.0
    vibrato_cents: float = 0.0
    bend_cents: float = 0.0
    body: tuple = ()
    stiffness: float = 0.0
    buzz: float = 0.0
    tremolo_hz: float = 0.0
    vibrato_start: float = 0.0
    bend_points: tuple = ()
    harmonic: int = 1


def string_tone(spec, rate):
    """Fractional-delay feedback string with explicit seed and time-varying pitch.
    Body modes are a parallel resonator approximation, not a named instrument.
    """
    if (type(rate) is not int or rate < 8000 or type(spec.length) is not int
            or not 1 <= spec.length <= 30*rate or type(spec.seed) is not int
            or not 20 <= spec.hz <= rate/8 or not 0.02 <= spec.decay <= 30
            or not 0 <= spec.damping <= .9 or not .02 <= spec.pluck_position <= .98
            or not 0 <= spec.vibrato_hz <= 30 or not 0 <= spec.vibrato_cents <= 200
            or not -1200 <= spec.bend_cents <= 1200 or len(spec.body) > 16):
        raise ValueError("invalid string parameters")
    for f, decay, gain in spec.body:
        if not 20 <= f < rate/2 or not .01 <= decay <= 30 or not 0 <= gain <= 1:
            raise ValueError("invalid body mode")
    if (not -.75 <= spec.stiffness <= .75 or not 0 <= spec.buzz <= 1
            or not 0 <= spec.tremolo_hz <= 30 or not 0 <= spec.vibrato_start <= 30
            or type(spec.harmonic) is not int or not 1 <= spec.harmonic <= 8):
        raise ValueError("invalid articulation")
    points = spec.bend_points
    if any(type(i) is not int or not 0 <= i < spec.length or not -1200 <= c <= 1200
           for i,c in points) or any(b[0]<=a[0] for a,b in zip(points,points[1:])):
        raise ValueError("invalid bend anchors")
    cents_bounds = [0, spec.bend_cents] if not points else [c for _,c in points]
    ap_delay = (1-spec.stiffness)/(1+spec.stiffness) if spec.stiffness else 0
    compensation = spec.damping/(1-spec.damping)+ap_delay
    fundamental = spec.hz*spec.harmonic
    max_delay = rate/(fundamental*2**((min(cents_bounds)-spec.vibrato_cents)/1200))
    min_delay = rate/(fundamental*2**((max(cents_bounds)+spec.vibrato_cents)/1200))
    if min_delay-compensation < 4:
        raise ValueError("pitch modulation outside supported band")
    size = math.ceil(max(max_delay,rate/fundamental))+4
    buf = [0.0]*size
    rng = random.Random(spec.seed)
    period = round(rate/fundamental)
    for j in range(period):
        p = j/period
        shape = p/spec.pluck_position if p <= spec.pluck_position else (1-p)/(1-spec.pluck_position)
        buf[(-period+j)%size] = .6*(shape-.5)+.04*rng.uniform(-1,1)
    modes = [(2*math.exp(-1/(rate*d))*math.cos(TAU*f/rate),
              math.exp(-2/(rate*d)),gain,0.0,0.0) for f,d,gain in spec.body]
    result = []
    low = 0.0
    ap_x = ap_y = 0.0
    for i in range(spec.length):
        t = i/rate
        bend = _bend_at(points,i) if points else spec.bend_cents*i/max(1,spec.length-1)
        vib_t = max(0,t-spec.vibrato_start)
        cents = bend+spec.vibrato_cents*min(1,vib_t/.15)*math.sin(TAU*spec.vibrato_hz*vib_t)
        hz = fundamental*2**(cents/1200)
        delay = rate/hz-compensation
        pos = i-delay
        k = math.floor(pos)
        f = pos-k
        v = buf[k%size]*(1-f)+buf[(k+1)%size]*f
        low = (1-spec.damping)*v+spec.damping*low
        feedback = math.exp(math.log(.001)/(hz*spec.decay))
        x = low
        if spec.stiffness:
            x = spec.stiffness*low+ap_x-spec.stiffness*ap_y
            ap_x,ap_y = low,x
        if spec.buzz:
            x = (1-spec.buzz)*x+spec.buzz*math.tanh(3*x)/3
        if spec.tremolo_hz and i and int(t*spec.tremolo_hz)!=int((i-1)/rate*spec.tremolo_hz):
            x += .15*rng.uniform(-1,1)
        buf[i%size] = max(-1,min(1,x*feedback))
        color = 0.0
        for j,(a,b,g,y1,y2) in enumerate(modes):
            y = .002*v+a*y1-b*y2
            color += g*y
            modes[j] = (a,b,g,y,y1)
        fade = min(1,i/max(1,rate*.002),(spec.length-1-i)/max(1,rate*.008))
        result.append(math.tanh(v+color)*max(0,fade))
    return result


@dataclass(frozen=True)
class SampleZone:
    id: str
    root_midi: int
    velocity_low: int
    velocity_high: int
    variant: int


def choose_zone(zones, midi, velocity, event_index):
    """Choose an explicitly provided local zone; no library scanning or downloads."""
    if (type(midi) is not int or not 0 <= midi <= 127 or type(velocity) is not int
            or not 1 <= velocity <= 127 or type(event_index) is not int or event_index < 0
            or not zones):
        raise ValueError("invalid sample request")
    if any(not z.id or not 0 <= z.root_midi <= 127 or not 1 <= z.velocity_low <= z.velocity_high <= 127
           or type(z.variant) is not int or z.variant < 0 for z in zones):
        raise ValueError("invalid sample zone")
    eligible = [z for z in zones if z.velocity_low <= velocity <= z.velocity_high]
    if not eligible:
        raise ValueError("no authorized velocity layer")
    distance = min(abs(z.root_midi-midi) for z in eligible)
    nearest = [z for z in eligible if abs(z.root_midi-midi)==distance]
    root = min(z.root_midi for z in nearest)
    nearest = sorted((z for z in nearest if z.root_midi==root),key=lambda z:(z.variant,z.id))
    return nearest[event_index%len(nearest)]


def pitched_sample(pcm, source_rate, rate, semitones, length, loop=None):
    """Linear-interpolated local mono sample; explicit validated loop boundaries.
    Does not load files, find loops, or establish sample licensing.
    """
    if (not pcm or not all(math.isfinite(v) and abs(v)<=1 for v in pcm)
            or type(source_rate) is not int or source_rate < 8000 or type(rate) is not int or rate < 8000
            or not -24 <= semitones <= 24 or type(length) is not int or not 1 <= length <= rate*30):
        raise ValueError("invalid sample")
    if loop is not None:
        if (len(loop)!=2 or any(type(i) is not int for i in loop)
                or not 0<=loop[0]<loop[1]<=len(pcm) or loop[1]-loop[0]<2):
            raise ValueError("invalid loop")
    step = source_rate/rate*2**(semitones/12)
    out = []
    for i in range(length):
        pos = i*step
        if loop and pos >= loop[1]:
            pos = loop[0]+(pos-loop[0])%(loop[1]-loop[0])
        k = int(pos)
        if k>=len(pcm):
            v = 0.0
        else:
            j = k+1
            if loop and j==loop[1]:
                j=loop[0]
            f = pos-k
            v = pcm[k]*(1-f)+(pcm[j] if j<len(pcm) else 0.0)*f
        out.append(v)
    return out


def place_mono(left,right,signal,start,gain,pan):
    """Shared sample placement for approved procedural or sampled notes."""
    if (len(left)!=len(right) or type(start) is not int or start<0
            or start+len(signal)>len(left) or not 0<=gain<=1 or not -1<=pan<=1
            or any(not math.isfinite(v) or abs(v)>1 for v in signal)):
        raise ValueError("invalid mix placement")
    angle=(pan+1)*math.pi/4
    l,r=math.cos(angle)*gain,math.sin(angle)*gain
    for i,v in enumerate(signal,start):
        left[i]+=v*l
        right[i]+=v*r

def _bend_at(points,index):
    j=bisect.bisect_right([p[0] for p in points],index)
    if j==0:
        return points[0][1]
    if j==len(points):
        return points[-1][1]
    a,x=points[j-1]; b,y=points[j]
    return x+(y-x)*(index-a)/(b-a)


def note_hz(midi):
    if isinstance(midi,bool) or not math.isfinite(midi) or not 0<=midi<=127:
        raise ValueError("invalid MIDI pitch")
    return 440*2**((midi-69)/12)


def note_envelope(pcm,hold,release,attack=0):
    """Exact held and release extent; no automatic sustain or added samples."""
    if (any(type(v) is not int or v<0 for v in (hold,release,attack))
            or hold+release!=len(pcm) or attack>hold
            or any(not math.isfinite(v) or abs(v)>1 for v in pcm)):
        raise ValueError("invalid envelope")
    out=[]
    for i,v in enumerate(pcm):
        g=1.0
        if attack and i<attack:
            g *= math.sin(math.pi*i/(2*attack))**2
        if i>=hold:
            u=1 if release==1 else (i-hold)/(release-1)
            g *= math.exp(math.log(.001)*u)*(1-u)
        out.append(v*g)
    return out


def modal_tone(rate,length,hz,modes,seed,velocity=1):
    """Damped partials, with per-mode amplitude and decay, below Nyquist."""
    if (type(rate) is not int or rate<8000 or type(length) is not int
            or not 1<=length<=30*rate or not 20<=hz<rate/2
            or type(seed) is not int or not 0<=velocity<=1 or not 1<=len(modes)<=32):
        raise ValueError("invalid modal note")
    if any(not math.isfinite(r) or r<=0 or not 0<=gain<=1 or not .01<=d<=30 for r,gain,d in modes):
        raise ValueError("invalid partial")
    audible=[(hz*r,g,d) for r,g,d in modes if hz*r<rate/2 and g>0]
    if not audible:
        raise ValueError("no audible modes")
    rng=random.Random(seed)
    partials=[(f,g,d,rng.uniform(0,TAU)) for f,g,d in audible]
    norm=max(1,sum(g for _,g,_,_ in partials))
    return [sum(g*math.sin(TAU*f*i/rate+phase)*math.exp(-i/(rate*d))
                for f,g,d,phase in partials)*velocity/norm
            *max(0,min(1,i/max(1,.002*rate),(length-1-i)/max(1,.008*rate)))
            for i in range(length)]


def sample_observation(pcm,window,threshold=.01):
    """Relative peak onset and maximum contiguous-window RMS, not pitch detection."""
    if (not pcm or type(window) is not int or not 1<=window<=len(pcm)
            or not 0<threshold<=1 or any(not math.isfinite(v) or abs(v)>1 for v in pcm)):
        raise ValueError("invalid observation")
    peak=max(map(abs,pcm))
    if peak==0:
        return {"onset":None,"peak":0.0,"max_rms":0.0}
    onset=next(i for i,v in enumerate(pcm) if abs(v)>=peak*threshold)
    energy=sum(v*v for v in pcm[:window])
    best=energy
    for i in range(window,len(pcm)):
        energy+=pcm[i]**2-pcm[i-window]**2
        best=max(best,energy)
    return {"onset":onset,"peak":peak,"max_rms":math.sqrt(max(0,best)/window)}


def extend_sustain(pcm,length,region,grain,overlap,search,seed):
    """Extend within an accepted steady region using seeded phase matching and
    raised-cosine crossfade. Explicit extent, no loop discovery."""
    if (not pcm or any(not math.isfinite(v) or abs(v)>1 for v in pcm)
            or type(length) is not int or not 1<=length<=3_000_000
            or type(seed) is not int or len(region)!=2
            or any(type(v) is not int for v in (*region,grain,overlap,search))):
        raise ValueError("invalid sustain")
    a,b=region
    if not 0<=a<b<=len(pcm) or not 2<=overlap<grain or search<0 or search>4096 or b-a<grain+2*search:
        raise ValueError("steady region too short")
    if length<=len(pcm):
        return list(pcm[:length])
    rng=random.Random(seed)
    out=list(pcm[:b])
    while len(out)<length:
        ref=out[-overlap:]
        target=rng.randint(a+search,b-grain-search)
        def error(k):
            seg=pcm[k:k+overlap]
            rr=sum(v*v for v in ref); ss=sum(v*v for v in seg)
            if rr<1e-14 or ss<1e-14:
                return sum((x-y)**2 for x,y in zip(ref,seg))
            return 1-sum(x*y for x,y in zip(ref,seg))/math.sqrt(rr*ss)
        start=min(range(target-search,target+search+1),key=error)
        g=list(pcm[start:start+grain])
        for i in range(overlap):
            w=.5-.5*math.cos(math.pi*i/(overlap-1))
            out[-overlap+i]=ref[i]*(1-w)+g[i]*w
        out.extend(g[overlap:])
    return out[:length]


def room_impulse(rate,decay,predelay,damping,seed):
    """Seeded stereo impulse data for an authorized convolution provider."""
    if (type(rate) is not int or not 8000<=rate<=192000 or not .02<=decay<=5
            or type(predelay) is not int or not 0<=predelay<=rate
            or not 0<=damping<=.99 or type(seed) is not int):
        raise ValueError("invalid room")
    channels=[]
    for channel in range(2):
        rng=random.Random(seed+channel)
        low=0.0; values=[]
        for i in range(round(rate*decay)):
            white=rng.uniform(-1,1)
            low=(1-damping)*white+damping*low
            values.append(low*math.exp(math.log(.001)*i/(rate*decay)))
        energy=math.sqrt(sum(x*x for x in values))
        channels.append([0.0]*predelay+[x/max(1,energy) for x in values])
    return tuple(channels)


def write_pcm16(path,rate,left,right):
    """Create a new exact-length stereo PCM16 WAV for the existing mux owner."""
    if (type(rate) is not int or rate not in (24000,44100,48000)
            or not left or len(left)!=len(right)
            or any(not math.isfinite(v) or abs(v)>1 for ch in (left,right) for v in ch)):
        raise ValueError("invalid or clipped PCM")
    with Path(path).open("xb") as f:
        with wave.open(f,"wb") as w:
            w.setnchannels(2);w.setsampwidth(2);w.setframerate(rate)
            w.writeframes(b"".join(struct.pack("<hh",round(x*32767),round(y*32767)) for x,y in zip(left,right)))
    return {"samples_per_channel":len(left),"rate":rate,"channels":2}
