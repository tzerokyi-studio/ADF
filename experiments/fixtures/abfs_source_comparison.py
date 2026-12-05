"""Execute reviewed upstream function slices, not the ABFS provider/runtime.

Go stdlib only, existing compiler, public pinned source bytes with Git blob
checks. Temporary harness provides the narrow regular-file types and an
in-memory map store; no mount, install, remote execution or upstream scripts.
"""
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / 'tools' / p) for p in ('verify', 'analyze', 'transform')]
from batch_plan import plan
from content_cache import cached_observed_bytes
from evidence_json import contract_hash
from skill_parity import decide

REV = 'cf026bcbdb5bf8bb49685c765ce5038da7577398'
SOURCES = {
    'binding/evalprocess.go': 'cd2451febb9ff1c95c136600954bf411c244c3d7',
    'shared/entities/patch.go': '5fa2f9e309f918fc46919e9523d269065f5a232e',
    'maps/maps.go': '891ccc6c4b37de1df7dfd1236e280c6422b1b843',
}


def fetch(path):
    url = 'https://raw.githubusercontent.com/google/abfs/' + REV + '/' + path
    with urllib.request.urlopen(url, timeout=20) as f:
        data = f.read(2 * 1024 * 1024 + 1)
    if len(data) > 2 * 1024 * 1024:
        raise ValueError('oversized source')
    blob = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
    if blob != SOURCES[path]:
        raise ValueError('source identity mismatch: ' + path)
    return data.decode('utf-8')


def function(source, name):
    start = source.index(name)
    end = source.index('\n}', start) + 2
    return source[start:end].replace('entities.', '')


HEADER = '''
package main
import ("context"; "fmt"; "reflect"; "time"; "encoding/json"; "os"; "sort"; "crypto/sha256")
type Hash string
type FileMode int
const FileModeDir FileMode = 1
type PatchEntry struct { Path string; Mode FileMode; State PatchEntryState }
type CASStore interface {
    MapResults(context.Context, Hash) ([]Hash, error)
    RefreshMapResults(context.Context, Hash) error
    GetObject(context.Context, Hash) ([]byte, error)
    PutObject(context.Context, Hash, []byte) error
    AddMapResult(context.Context, Hash, Hash) error
}
'''

HARNESS = '''
type Foot struct { DR, DW, AR, AW []string }
type Diff struct { ExtraR, ExtraW, MissingR, MissingW []string }
func set(xs []string) map[string]struct{} {
    m := map[string]struct{}{}
    for _, x := range xs { m[x] = struct{}{} }
    return m
}
func keys(m map[string]struct{}) []string {
    a := []string{}
    for k := range m { a = append(a, k) }
    sort.Strings(a)
    return a
}
func classify(f Foot) Diff {
    in, out := set(f.DR), set(f.DW)
    extraR, extraW := map[string]struct{}{}, map[string]struct{}{}
    rsp, dep := "", ""
    for _, x := range f.AR {
        p := &PatchEntry{Path:x}
        processReadPatch(p, in, map[string]struct{}{}, &rsp, map[string]struct{}{}, map[string]struct{}{})
        if p.State == PatchEntryStateExtraRead { extraR[x] = struct{}{} }
    }
    for _, x := range f.AW {
        p := &PatchEntry{Path:x}
        processWritePatch(p, out, &dep)
        if p.State == PatchEntryStateExtraWrite { extraW[x] = struct{}{} }
    }
    return Diff{keys(extraR),keys(extraW),keys(in),keys(out)}
}
type Pair struct { Name, Value string; Present bool }
type Obj struct { Source, Value string; Reads []Pair; hash Hash; encoded []byte }
func (o *Obj) GetHash() Hash { return o.hash }
func (o *Obj) GetEncoded() []byte { return o.encoded }
func (o *Obj) Encode() error {
    b, err := json.Marshal(o)
    if err != nil { return err }
    o.encoded = b; o.hash = Hash(fmt.Sprintf("%x", sha256.Sum256(b))); return nil
}
func (o *Obj) Decode(h Hash, b []byte) error {
    if err := json.Unmarshal(b, o); err != nil { return err }
    o.hash, o.encoded = h, b; return nil
}
type Store struct { objects map[Hash][]byte; maps map[Hash][]Hash }
func (s *Store) MapResults(_ context.Context, k Hash) ([]Hash,error) { return s.maps[k],nil }
func (s *Store) RefreshMapResults(_ context.Context, _ Hash) error { return nil }
func (s *Store) GetObject(_ context.Context, k Hash) ([]byte,error) {
    b, ok := s.objects[k]; if !ok { return nil, fmt.Errorf("missing object") }; return b,nil
}
func (s *Store) PutObject(_ context.Context,k Hash,b []byte) error { s.objects[k]=b;return nil }
func (s *Store) AddMapResult(_ context.Context,k,v Hash) error {
    s.maps[k]=append([]Hash{v},s.maps[k]...); return nil
}
type Answer struct { Value string; Hit bool; InvalidCount int }
func get(s map[string]string, name string) Pair {
    v, ok := s[name]; return Pair{name,v,ok}
}
func cached(states []map[string]string) []Answer {
    store := &Store{map[Hash][]byte{},map[Hash][]Hash{}}
    answers := []Answer{}
    for _, snapshot := range states {
        req := &MapRequest{
            Input:&Obj{Source:"same"}, Store:store,
            OutputDecode: func(h Hash,b []byte)(MapObject,error) { o:=new(Obj);err:=o.Decode(h,b);return o,err },
            Validator: func(v MapObject)(bool,error) {
                for _, p := range v.(*Obj).Reads { if get(snapshot,p.Name)!=p { return false,nil } }
                return true,nil
            },
            MapFunc: func(_ MapObject)(MapObject,error) {
                selector := get(snapshot,"selector")
                name := selector.Value; if name=="" { name="a" }
                value := get(snapshot,name)
                result:=value.Value; if !value.Present { result="ABSENT" }
                return &Obj{Value:"S:!"+result,Reads:[]Pair{selector,value}},nil
            },
        }
        value, err := Map(context.Background(),req); if err!=nil { panic(err) }
        answers=append(answers,Answer{value.(*Obj).Value,req.CacheHit,req.InvalidCount})
    }
    return answers
}
func main() {
    var request struct { Footprints []Foot; States []map[string]string }
    if err:=json.NewDecoder(os.Stdin).Decode(&request);err!=nil { panic(err) }
    diffs:=[]Diff{}
    for _, f:=range request.Footprints { diffs=append(diffs,classify(f)) }
    if err:=json.NewEncoder(os.Stdout).Encode(map[string]any{"footprints":diffs,"cache":cached(request.States)});err!=nil { panic(err) }
}
'''


def fixture():
    subsets = [list(x) for n in range(3) for x in itertools.combinations(('a', 'b'), n)]
    footprints = [dict(zip(('DR', 'DW', 'AR', 'AW'), xs))
                  for xs in itertools.product(subsets, repeat=4)]
    state = {'selector': 'a', 'a': 'one', 'b': 'two', 'noise': 'x'}
    states = [state, state | {'noise': 'y'}, state | {'a': 'changed'},
              state | {'selector': 'b'}, state | {'selector': 'b', 'a': 'changed'},
              state, {k:v for k,v in state.items() if k != 'a'},
              state | {'a': ''}, {k:v for k,v in state.items() if k != 'a'}]
    return {'Footprints': footprints, 'States': states}


def expected(request):
    diffs = []
    for f in request['Footprints']:
        dr, dw, ar, aw = (set(f[k]) for k in ('DR', 'DW', 'AR', 'AW'))
        diffs.append(dict(ExtraR=sorted(ar-dr), ExtraW=sorted(aw-dw),
                          MissingR=sorted(dr-ar), MissingW=sorted(dw-aw)))
    values = ['one', 'one', 'changed', 'two', 'two', 'one', 'ABSENT', '', 'ABSENT']
    hits = [False, True, False, False, True, True, False, False, True]
    return {'footprints': diffs, 'cache': [dict(Value='S:!' + v, Hit=h) for v,h in zip(values,hits)],
            'diagnostics': [0,0,1,2,0,2,3,4,1]}


def candidate(request, root):
    diffs = []
    for f in request['Footprints']:
        unit = dict(id='x', estimate_ms=1, depends_on=[], acceptance='fixture',
                    reads=f['DR'], writes=f['DW'], footprint_complete=True,
                    observed_footprint=dict(reads=f['AR'], writes=f['AW'], complete=True))
        r = plan(dict(schema='adf/batch-plan@1', budget_ms=None, units=[unit]))['footprint_observations'][0]
        diffs.append(dict(ExtraR=r['undeclared_reads'], ExtraW=r['undeclared_writes'],
                          MissingR=r['unobserved_declared_reads'], MissingW=r['unobserved_declared_writes']))
    answers = []
    diagnostics = []
    def transform(source, config, read):
        name = (read('selector') or b'a').decode()
        value = read(name)
        return source + config + (b'ABSENT' if value is None else value)
    for snapshot in request['States']:
        def lookup(name):
            v = snapshot.get(name)
            return None if v is None else v.encode()
        value, hit, report = cached_observed_bytes(root/'test.db', b'S:', 'fixture@1', b'!', lookup,
                                           transform, complete=True, diagnostics=True)
        answers.append(dict(Value=value.decode(), Hit=hit))
        diagnostics.append(report['validator_mismatches'])
    return {'footprints': diffs, 'cache': answers, 'diagnostics': diagnostics}


def main():
    go = shutil.which('go')
    if go is None:
        raise RuntimeError('existing Go compiler unavailable; source comparison UNKNOWN')
    source = {path:fetch(path) for path in SOURCES}
    ep, patch, maps = (source[p] for p in SOURCES)
    state_types = patch[patch.index('type PatchEntryState int'):patch.index('// Const patch entry names')]
    code = HEADER + state_types + '\n' + function(patch, 'func (s PatchEntryState) IsStateSetByTap') + '\n'
    code += function(patch, 'func (p *PatchEntry) SetState') + '\n'
    code += function(ep, 'func processReadPatch') + '\n' + function(ep, 'func processWritePatch') + '\n'
    code += maps[maps.index('type MapObject interface'):].replace('entities.', '') + '\n' + HARNESS
    request = fixture()
    want = expected(request)
    env = os.environ | {'GO111MODULE':'off','GOTOOLCHAIN':'local','GOPROXY':'off','GOSUMDB':'off','GOWORK':'off','GOFLAGS':'-p=2'}
    with tempfile.TemporaryDirectory(prefix='adf-abfs-source-') as tmp:
        root = Path(tmp)
        (root/'main.go').write_text(code, encoding='utf-8')
        raw = subprocess.check_output([go, 'run', str(root/'main.go')], input=json.dumps(request).encode(),
                                      cwd=root, env=env, timeout=120)
        original = json.loads(raw)
        original['diagnostics'] = [row.pop('InvalidCount') for row in original['cache']]
        actual = candidate(request, root)
    environment = contract_hash([platform.platform(),sys.version,subprocess.check_output([go,'version'],env=env,text=True).strip()])
    grader = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    run = 'https://github.com/tzerokyi-studio/ADF/actions/runs/' + os.environ.get('GITHUB_RUN_ID','local')
    attempt = os.environ.get('GITHUB_RUN_ATTEMPT','local')
    for key, effect, owner in (
        ('footprints','abfs.regular-declared-observed-difference','tools/analyze/batch_plan.py'),
        ('cache','abfs.map-candidate-selection','tools/transform/content_cache.py'),
        ('diagnostics','abfs.map-validator-mismatch-count','tools/transform/content_cache.py'),
    ):
        criterion = 'known-answer'
        case = key
        relevant = request['Footprints' if key=='footprints' else 'States']
        contract = dict(source_sha256=contract_hash([REV,SOURCES,code]),
                        candidate_sha256=hashlib.sha256((ROOT/owner).read_bytes()).hexdigest(),
                        environment_sha256=environment,grader_sha256=grader,
                        required_effects=[effect],
                        cases=[dict(id=case,task_sha256=contract_hash([relevant,want[key]]),trials=1,
                                    criteria=[dict(id=criterion,effect=effect,requirement='all frozen finite outputs equal independent known answers')])])
        digest = contract_hash(contract)
        record = dict(schema='adf/skill-parity@1',contract=contract,observations=[])
        for arm, got in [('source',original[key]),('candidate',actual[key])]:
            marker = 'ABFS_OBSERVATION ' + key + ' ' + arm
            print(marker, json.dumps(dict(count=len(got),sha256=contract_hash(got),expected=contract_hash(want[key]),match=got==want[key])))
            record['observations'].append(dict(case=case,trial=1,arm=arm,contract_sha256=digest,
                run_id=run+'/'+attempt+'/'+key+'/'+arm,artifact=run+'#'+marker.replace(' ','-'),
                obligations=[dict(gate=criterion,verdict='PASS' if got==want[key] else 'FAIL',sources=[run+' '+marker])]))
        print('ABFS_PARITY_RECORD',key,json.dumps(record,separators=(',',':')))
        verdict = decide(record)
        print('ABFS_SCOPED_SOURCE_COMPARISON',key,verdict['verdict'],len(want[key]))
        if verdict['verdict'] != 'PASS':
            raise SystemExit(2)


if __name__ == '__main__':
    main()
