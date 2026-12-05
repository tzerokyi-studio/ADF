"""Compact American-English phone Quarks and approximate spelling rules."""
import re
from pathlib import Path

VOWELS = {'IY':(270,2300,3000),'IH':(400,2000,2550),'EH':(530,1850,2500),
          'AE':(660,1700,2400),'AA':(730,1100,2450),'AO':(570,850,2400),
          'UH':(440,1000,2250),'UW':(300,850,2300),'AH':(640,1200,2400),
          'AX':(480,1450,2500),'ER':(490,1350,1700)}
GLIDES = {'EY':('EH','IY'),'AY':('AA','IY'),'AW':('AA','UW'),
          'OW':('AO','UW'),'OY':('AO','IY')}
SONORANTS = {'M':(250,1000,2200),'N':(270,1600,2600),'NG':(270,1050,2300),
             'L':(360,1500,2600),'R':(330,1200,1650),'W':(300,750,2300),'Y':(280,2300,3000)}
FRICATIVES = {'F':(1800,75,1),'V':(1800,65,.65),'TH':(3600,75,1),'DH':(3600,60,.65),
              'S':(5200,85,1),'Z':(5200,75,.65),'SH':(3000,90,1),'ZH':(3000,75,.65),
              'HH':(1400,60,1),'CH':(3300,85,1),'JH':(3300,75,.65)}
STOPS = {'P':(1000,45,1),'B':(1000,20,.65),'T':(4000,45,1),
         'D':(4000,20,.65),'K':(1800,45,1),'G':(1800,20,.65)}
PHONES = set(VOWELS)|set(GLIDES)|set(SONORANTS)|set(FRICATIVES)|set(STOPS)
WORDS = dict(line.split(':',1) for line in '''a:AH0
an:AE1 N
and:AE1 N D
are:AA1 R
as:AE1 Z
at:AE1 T
be:B IY1
been:B IH1 N
but:B AH1 T
by:B AY1
can:K AE1 N
could:K UH1 D
do:D UW1
does:D AH1 Z
done:D AH1 N
for:F AO1 R
from:F R AH1 M
have:HH AE1 V
has:HH AE1 Z
he:HH IY1
her:HH ER1
here:HH IH1 R
hello:HH AH0 L OW1
hi:HH AY1
how:HH AW1
I:AY1
in:IH1 N
is:IH1 Z
it:IH1 T
its:IH1 T S
me:M IY1
my:M AY1
no:N OW1
not:N AA1 T
now:N AW1
of:AH1 V
off:AO1 F
on:AA1 N
one:W AH1 N
only:OW1 N L IY0
or:AO1 R
our:AW1 ER0
out:AW1 T
people:P IY1 P AH0 L
please:P L IY1 Z
said:S EH1 D
say:S EY1
she:SH IY1
should:SH UH1 D
some:S AH1 M
the:DH AH0
their:DH EH1 R
them:DH EH1 M
there:DH EH1 R
these:DH IY1 Z
they:DH EY1
this:DH IH1 S
that:DH AE1 T
those:DH OW1 Z
through:TH R UW1
to:T UW1
too:T UW1
two:T UW1
use:Y UW1 Z
very:V EH1 R IY0
was:W AA1 Z
we:W IY1
were:W ER1
what:W AH1 T
when:W EH1 N
where:W EH1 R
which:W IH1 CH
who:HH UW1
why:W AY1
will:W IH1 L
with:W IH1 TH
would:W UH1 D
yes:Y EH1 S
you:Y UW1
your:Y AO1 R
world:W ER1 L D
english:IH1 NG G L IH0 SH
korean:K AO0 R IY1 AH0 N
language:L AE1 NG G W IH0 JH
switch:S W IH1 CH
speak:S P IY1 K
speech:S P IY1 CH
voice:V OY1 S
welcome:W EH1 L K AH0 M
back:B AE1 K
again:AH0 G EH1 N
thanks:TH AE1 NG K S
thank:TH AE1 NG K
video:V IH1 D IY0 OW0
audio:AO1 D IY0 OW0
model:M AA1 D AH0 L
engine:EH1 N JH AH0 N
computer:K AH0 M P Y UW1 T ER0
file:F AY1 L
save:S EY1 V
open:OW1 P AH0 N
start:S T AA1 R T
stop:S T AA1 P
click:K L IH1 K
button:B AH1 T AH0 N
blue:B L UW1
ball:B AO1 L
moves:M UW1 V Z
up:AH1 P
stairs:S T EH1 R Z
first:F ER1 S T
next:N EH1 K S T
nowadays:N AW1 AH0 D EY2 Z
read:R IY1 D
live:L IH1 V
I'm:AY1 M
it's:IH1 T S
don't:D OW1 N T
can't:K AE1 N T
we're:W IH1 R
let's:L EH1 T S'''.splitlines())
WORDS = {k.lower():v for k,v in WORDS.items()}
LETTERS = dict(zip('ABCDEFGHIJKLMNOPQRSTUVWXYZ', ('EY1','B IY1','S IY1','D IY1','IY1','EH1 F','JH IY1','EY1 CH','AY1','JH EY1','K EY1','EH1 L','EH1 M','EH1 N','OW1','P IY1','K Y UW1','AA1 R','EH1 S','T IY1','Y UW1','V IY1','D AH1 B AH0 L Y UW0','EH1 K S','W AY1','Z IY1')))
RULES = {'tion':'SH AH0 N','sion':'ZH AH0 N','tch':'CH','dge':'JH','igh':'AY1','eigh':'EY1','ch':'CH','sh':'SH','th':'TH','ph':'F','ng':'NG','ck':'K','qu':'K W','wh':'W','ee':'IY1','ea':'IY1','oo':'UW1','ai':'EY1','ay':'EY1','oa':'OW1','ow':'AW1','ou':'AW1','oi':'OY1','oy':'OY1','er':'ER1','ir':'ER1','ur':'ER1','ar':'AA1 R','or':'AO1 R','au':'AO1','aw':'AO1'}
SINGLE = dict(zip('abcdefghijklmnopqrstuvwxyz', 'AE1 B K D EH1 F G HH IH1 JH K L M N AA1 P K R S T AH1 V W K+S Y Z'.split()))
LONG = dict(zip('aioue',('EY1','AY1','OW1','UW1','IY1')))


def load_lexicon(path):
    """Explicitly supplied CMUdict-style text; first pronunciation per spelling."""
    result={}
    for line in Path(path).read_text(encoding='utf-8').splitlines():
        parts=line.split('#',1)[0].split()
        if len(parts)<2 or parts[0].startswith(';'): continue
        word=re.sub(r'\(\d+\)$','',parts[0]).lower()
        phones=tuple(parts[1:])
        if all(re.fullmatch(r'[A-Z]+[012]?',p) and p.rstrip('012') in PHONES for p in phones):
            result.setdefault(word,phones)
    if not result: raise ValueError('no supported pronunciation entries')
    return result


def pronounce(word, lexicon=None):
    key=word.lower().replace('’',"'")
    if not re.fullmatch(r"[a-z]+(?:'[a-z]+)*", key): raise ValueError('invalid English word')
    if lexicon and key in lexicon: return tuple(lexicon[key]),'lexicon'
    if word.isalpha() and word.isupper() and 2<=len(word)<=6:
        return tuple(p for c in word for p in LETTERS[c].split()),'initialism'
    if key in WORDS: return tuple(WORDS[key].split()),'builtin'
    if key.endswith("'s"):
        base,origin=pronounce(key[:-2],lexicon)
        tail=base[-1].rstrip('012')
        return base+ (('IH0','Z') if tail in ('S','Z','SH','ZH','CH','JH') else ('S',) if tail in ('P','T','K','F','TH') else ('Z',)),origin
    w=key.replace("'",''); out=[]; i=0; stressed=False
    silent_e=len(w)>3 and w[-1]=='e' and w[-2] not in 'aeiouy' and w[-3] in LONG
    while i<len(w):
        if silent_e and i==len(w)-1: break
        if silent_e and i==len(w)-3:
            found=LONG[w[i]]; i+=1
        else:
            chunk=next((w[i:i+n] for n in (4,3,2) if w[i:i+n] in RULES and len(w[i:i+n])==n),None)
            if chunk: found=RULES[chunk]; i+=len(chunk)
            else:
                c=w[i]; nxt=w[i+1:i+2]; i+=1
                if c in 'cg' and nxt and nxt in 'eiy': found='S' if c=='c' else 'JH'
                elif c=='y' and i>1: found='IY0' if i==len(w) else 'IH1'
                elif c=='e' and i==len(w) and len(w)>2: continue
                else: found=SINGLE[c].replace('+',' ')
                if nxt==c and c not in 'aeiouy': i+=1
        for p in found.split():
            if p[-1:] in '12':
                if stressed: p=p[:-1]+'0'
                stressed=True
            out.append(p)
    return tuple(out),'guess'
