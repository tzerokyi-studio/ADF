"""Small offline Korean/English formant demonstrator; standard library only."""
import argparse
import json
import math
import random
import re
import struct
import unicodedata
import wave
from pathlib import Path

import formant_en as en

RATE = 16000
ONSET = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ"
VOWEL = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ"
CODA = " ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ"
FORMANTS = {"ㅏ": (740,1160,2600), "ㅔ": (455,1990,2800),
            "ㅓ": (550,905,2500), "ㅗ": (370,700,2500),
            "ㅜ": (330,815,2400), "ㅡ": (360,1360,2600), "ㅣ": (280,2290,3000)}
GLIDES = {"ㅐ":("ㅔ","ㅔ"),"ㅑ":("ㅣ","ㅏ"),"ㅒ":("ㅣ","ㅔ"),"ㅕ":("ㅣ","ㅓ"),"ㅖ":("ㅣ","ㅔ"),"ㅘ":("ㅜ","ㅏ"),"ㅙ":("ㅜ","ㅔ"),"ㅚ":("ㅜ","ㅔ"),"ㅛ":("ㅣ","ㅗ"),"ㅝ":("ㅜ","ㅓ"),"ㅞ":("ㅜ","ㅔ"),"ㅟ":("ㅜ","ㅣ"),"ㅠ":("ㅣ","ㅜ"),"ㅢ":("ㅡ","ㅣ")}
FINAL = dict(zip(CODA, " ㄱㄱㄱㄴㄴㄴㄷㄹㄱㅁㄹㄹㄹㅂㄹㅁㅂㅂㄷㄷㅇㄷㄷㄱㄷㅂㄷ"))
BURST = {"ㄱ":(1700,35),"ㄲ":(1700,12),"ㅋ":(1700,75),"ㄷ":(3500,35),"ㄸ":(3500,12),"ㅌ":(3500,75),"ㅂ":(1000,30),"ㅃ":(1000,12),"ㅍ":(1000,75),"ㅈ":(3600,65),"ㅉ":(3600,45),"ㅊ":(3600,100),"ㅅ":(4700,95),"ㅆ":(4700,115),"ㅎ":(1400,65)}
NASAL = {"ㅁ":(250,1000,2200),"ㄴ":(270,1600,2600),"ㅇ":(270,1050,2300),"ㄹ":(350,1550,2800)}


def phonemes(text):
    """Bounded modern Hangul spelling-to-sound; use spoken spelling for exceptions."""
    out = []
    for ch in unicodedata.normalize("NFC", text):
        n = ord(ch)-0xAC00
        if 0 <= n < 11172:
            out.append([ONSET[n//588], VOWEL[n//28%21], CODA[n%28]])
        elif ch in VOWEL:
            out.append(["ㅇ", ch, " "])
        elif ch.isspace() or ch in ",.!?;:，。！？":
            if out and out[-1] is not None:
                out.append(None)
        else:
            raise ValueError(f"unsupported character {ch!r}; supply spoken Hangul")
    for a,b in zip(out,out[1:]):
        if a is None or b is None:
            continue
        c = a[2]
        if b[0] == "ㅇ" and c in ONSET and c not in "ㅇㅎ":
            a[2],b[0] = " ",c
        elif b[0] in "ㄴㅁ" and FINAL[c] in "ㄱㄷㅂ":
            a[2] = {"ㄱ":"ㅇ","ㄷ":"ㄴ","ㅂ":"ㅁ"}[FINAL[c]]
    return out


def speech_plan(text, lexicon=None):
    """Keep Korean-only behavior; switch scripts without switching engines."""
    text = unicodedata.normalize("NFC", text)
    if not re.search(r"[A-Za-z]", text):
        return phonemes(text)
    out = []
    for token in re.findall(r"[A-Za-z]+(?:['’][A-Za-z]+)*|[가-힣ㅏ-ㅣ]+|.", text, re.S):
        if re.match(r"[A-Za-z]", token):
            phones, source = en.pronounce(token, lexicon)
            out.append({"word":token,"en":phones,"source":source})
        elif token.isspace() or token in ",.!?;:，。！？":
            if out and out[-1] is not None: out.append(None)
        else:
            out.extend(phonemes(token))
    return out


def resonator(f,bw):
    r = math.exp(-math.pi*bw/RATE)
    return 2*r*math.cos(2*math.pi*f/RATE), -r*r, 1-r


def synthesize(text, output, pitch=125.0, speed=1.0, lexicon=None):
    if not 75 <= pitch <= 250 or not 0.5 <= speed <= 2 or len(text)>1000:
        raise ValueError("pitch 75..250, speed 0.5..2, max 1000 characters")
    phones = speech_plan(text, lexicon)
    if not any(p is not None for p in phones):
        raise ValueError("nonempty Korean or English text required")
    rng = random.Random(0); audio = []; phase = 0.0
    def segment(ms, start, end=None, gain=1., noise=0., f0=pitch):
        nonlocal phase
        n = max(1,round(ms*RATE/1000/speed)); end = end or start
        y1 = [0.]*3; y2 = [0.]*3; prev = 0.; coeff = []
        for i in range(n):
            if i%40 == 0:
                u=min(1.,i/max(1,n*.65))
                coeff=[resonator(a+(b-a)*u,w) for a,b,w in zip(start,end,(100,150,220))]
            phase += f0*(1.04-.08*i/n)/RATE
            pulse = 0.
            if phase>=1: phase-=1; pulse=1.
            white=rng.uniform(-1,1); excitation=(1-noise)*pulse+noise*.18*(white-prev); prev=white
            value=0.
            for j,(a,b,g) in enumerate(coeff):
                y=g*excitation+a*y1[j]+b*y2[j]; y2[j],y1[j]=y1[j],y
                value+=y*(1,.72,.36)[j]
            env=min(1.,(i+1)/80,(n-i)/100)
            audio.append(value*gain*env)
    def silence(ms): audio.extend([0.]*round(ms*RATE/1000/speed))
    def english(word):
        seq=word["en"]
        last=en.VOWELS["AX"]
        def nucleus(p):
            k=p.rstrip("012")
            if k=="AH" and p.endswith("0"): k="AX"
            return en.VOWELS.get(k) or (en.VOWELS[en.GLIDES[k][0]] if k in en.GLIDES else None)
        for i,p in enumerate(seq):
            k=p.rstrip("012"); target=nucleus(p)
            following=next((f for q in seq[i+1:] if (f:=nucleus(q))),last)
            if target:
                stress=p[-1:] in "12"
                finish=en.VOWELS[en.GLIDES[k][1]] if k in en.GLIDES else target
                segment(155 if k in en.GLIDES else 125 if stress else 78,
                        target,finish,gain=1.0 if stress else .78,f0=pitch*(1.08 if stress else .96))
                last=finish
            elif k in en.SONORANTS:
                f=en.SONORANTS[k]
                segment(65,f,following if i+1<len(seq) else f,gain=.7)
            elif k in en.STOPS or k in en.FRICATIVES:
                f,ms,noise=(en.STOPS if k in en.STOPS else en.FRICATIVES)[k]
                if k in en.STOPS: silence(28)
                segment(ms,(max(400,f/2),f,min(6900,f+1000)),gain=.65,noise=noise)
                if k in en.STOPS and i+1<len(seq):
                    segment(20,(max(300,following[0]*.7),f,following[2]),following,gain=.5)
            else: raise ValueError(f"unsupported English phone {p}")
    for p in phones:
        if isinstance(p,dict): english(p); continue
        if p is None: silence(95); continue
        c,v,t=p; g,n=GLIDES.get(v,(v,v)); target=FORMANTS[n]
        if c in BURST:
            f,ms=BURST[c]; silence(20 if c not in "ㅅㅆㅎ" else 0)
            segment(ms,(max(400,f/2),f,min(6500,f+1000)),gain=.65,noise=1.)
        elif c in NASAL and c != "ㅇ":
            segment(35 if c=="ㄹ" else 65,NASAL[c],target,gain=.65)
        if g!=n: segment(65,FORMANTS[g],target)
        segment(150,target)
        t=FINAL[t]
        if t in NASAL: segment(75,target,NASAL[t],gain=.65)
        elif t in "ㄱㄷㅂ": silence(45)
    peak=max(map(abs,audio))
    if not peak: raise ValueError("silent synthesis")
    pcm=struct.pack(f"<{len(audio)}h",*(round(x/peak*26000) for x in audio))
    with Path(output).open("xb") as f:
        with wave.open(f,"wb") as w:
            w.setparams((1,2,RATE,0,"NONE","not compressed")); w.writeframes(pcm)
    return {"provider":"adf-formant-ko-en","sample_rate":RATE,"samples":len(audio),"phonemes":phones,"english_guesses":[p["word"] for p in phones if isinstance(p,dict) and p["source"]=="guess"],"timing":"planned, not measured"}


if __name__ == "__main__":
    p=argparse.ArgumentParser(description=__doc__); p.add_argument("text"); p.add_argument("output"); p.add_argument("--pitch",type=float,default=125.); p.add_argument("--speed",type=float,default=1.)
    p.add_argument("--lexicon",type=Path,help="optional local ARPAbet pronunciation dictionary")
    a=p.parse_args(); print(json.dumps(synthesize(a.text,a.output,a.pitch,a.speed,en.load_lexicon(a.lexicon) if a.lexicon else None),ensure_ascii=False))
