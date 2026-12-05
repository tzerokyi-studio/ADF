"""Compare original pinned TapTrack and ADF projection on frozen finite cases."""
import hashlib
import json
import os
import platform
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT/'tools/analyze'))
from file_effects import surviving_outputs
sys.path.insert(0, str(ROOT/'tools/verify'))
from evidence_json import contract_hash
from skill_parity import decide

REV = 'cf026bcbdb5bf8bb49685c765ce5038da7577398'
BLOB = '618ba35e79a2e3c26ef49df00b7b18093da98003'
CASES = [
    ([], {}),
    ([['add','a','file'],['remove','a',None]], {}),
    ([['add','a','file'],['rename','a','b']], {'b':'file'}),
    ([['add','a','file'],['add','b','file'],['rename','a','b']], {'b':'file'}),
    ([['add','d','directory'],['add','d/f','file'],['rename','d','e']],
     {'e':'directory','e/f':'file'}),
    ([['add','d','directory'],['add','d/sub','directory'],['add','d/sub/l','symlink'],
      ['rename','d','e'],['remove','e/sub',None]],
     {'e':'directory'}),
    ([['add','d','directory'],['add','d/f','file'],['remove','d',None],
      ['add','d','directory'],['add','d/l','symlink']],
     {'d':'directory','d/l':'symlink'}),
    ([['add','a','directory'],['add','a/f','file'],['add','b','directory'],
      ['rename','a/f','b/f'],['remove','a',None]],
     {'b':'directory','b/f':'file'}),
]

HARNESS = r'''
package main
import ("encoding/json"; "io/fs"; "os"; "strings")
func main() {
    var cases [][][]string
    if err := json.NewDecoder(os.Stdin).Decode(&cases); err != nil { panic(err) }
    answers := []map[string]string{}
    for _, events := range cases {
        tracker := NewTapTrack()
        modes := map[string]fs.FileMode{}
        for _, event := range events {
            op, p, arg := event[0], event[1], event[2]
            switch op {
            case "add":
                mode := fs.FileMode(0644)
                if arg == "directory" { mode = fs.ModeDir | 0755 }
                if arg == "symlink" { mode = fs.ModeSymlink | 0777 }
                modes[p] = mode
                tracker.Add(p, mode)
            case "remove":
                tracker.Remove(p)
                for k := range modes { if k == p || strings.HasPrefix(k,p+"/") { delete(modes,k) } }
            case "rename":
                tracker.Rename(p,arg,modes[p])
                moved := map[string]fs.FileMode{}
                for k,v := range modes {
                    if k == p || strings.HasPrefix(k,p+"/") {
                        moved[arg+strings.TrimPrefix(k,p)] = v
                        delete(modes,k)
                    }
                }
                for k,v := range moved { modes[k]=v }
            }
        }
        result := map[string]string{}
        if err := tracker.Walk(func(p string, mode fs.FileMode) error {
            kind := "file"
            if mode.IsDir() { kind = "directory" }
            if mode&fs.ModeSymlink != 0 { kind = "symlink" }
            result[strings.TrimPrefix(p,"/")] = kind
            return nil
        }); err != nil { panic(err) }
        answers=append(answers,result)
    }
    if err := json.NewEncoder(os.Stdout).Encode(answers); err != nil { panic(err) }
}
'''


def main():
    url = 'https://raw.githubusercontent.com/google/abfs/'+REV+'/binding/tap/tap_resolve.go'
    with urllib.request.urlopen(url,timeout=20) as stream:
        data = stream.read(65537)
    if len(data)>65536 or hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()!=BLOB:
        raise ValueError('source identity mismatch')
    go = shutil.which('go')
    if go is None:
        raise RuntimeError('Go unavailable')
    env = os.environ | {'GO111MODULE':'off','GOTOOLCHAIN':'local','GOPROXY':'off','GOSUMDB':'off','GOWORK':'off','GOFLAGS':'-p=2'}
    events = [e for e,_ in CASES]
    want = [w for _,w in CASES]
    with tempfile.TemporaryDirectory(prefix='adf-abfs-track-') as tmp:
        root = Path(tmp)
        (root/'source.go').write_text(data.decode().replace('package tap','package main',1))
        (root/'main.go').write_text(HARNESS)
        wire = [[[op,p,a if a is not None else ''] for op,p,a in case] for case in events]
        original = json.loads(subprocess.check_output([go,'run','source.go','main.go'],
            input=json.dumps(wire).encode(),cwd=root,env=env,timeout=120))
    actual = [surviving_outputs(case,complete=True)['outputs'] for case in events]
    key = 'output-tracking'
    effect = 'abfs.surviving-output-paths'
    criterion = 'known-answer'
    contract = dict(source_sha256=contract_hash([REV,BLOB,HARNESS]),
        candidate_sha256=hashlib.sha256((ROOT/'tools/analyze/file_effects.py').read_bytes()).hexdigest(),
        environment_sha256=contract_hash([platform.platform(),sys.version,subprocess.check_output([go,'version'],env=env,text=True).strip()]),
        grader_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        required_effects=[effect],
        cases=[dict(id=key,task_sha256=contract_hash(CASES),trials=1,
                    criteria=[dict(id=criterion,effect=effect,requirement='all finite outputs equal independent known answers')])])
    run = 'https://github.com/tzerokyi-studio/ADF/actions/runs/' + os.environ.get('GITHUB_RUN_ID','local')
    attempt = os.environ.get('GITHUB_RUN_ATTEMPT','local')
    record = dict(schema='adf/skill-parity@1',contract=contract,observations=[])
    for arm,got in [('source',original),('candidate',actual)]:
        marker = 'ABFS_OBSERVATION ' + key + ' ' + arm
        print(marker,json.dumps(dict(count=len(got),sha256=contract_hash(got),expected=contract_hash(want),match=got==want)))
        record['observations'].append(dict(case=key,trial=1,arm=arm,contract_sha256=contract_hash(contract),
            run_id=run+'/'+attempt+'/'+key+'/'+arm,artifact=run+'#'+marker.replace(' ','-'),
            obligations=[dict(gate=criterion,verdict='PASS' if got==want else 'FAIL',sources=[run+' '+marker])]))
    print('ABFS_PARITY_RECORD',key,json.dumps(record,separators=(',',':')))
    verdict = decide(record)['verdict']
    print('ABFS_OUTPUT_TRACKING_SOURCE_COMPARISON',len(want),verdict)
    if verdict != 'PASS':
        raise AssertionError((original,actual,want))


if __name__ == '__main__':
    main()
