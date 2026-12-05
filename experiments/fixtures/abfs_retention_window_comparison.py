"""Finite source watermark comparison and native application-state boundary."""
from pathlib import Path
import sqlite3
from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go, compare, ROOT
import sys
sys.path.insert(0,str(ROOT/'tools/transform'))
from cache_retention import retention_window


def watermarks():
    blob='122d497c8b855f70112f7783fef5dcb28659815f'
    src=fetch('abfs',ABFS,'shared/cacheman/server/index.go',blob)
    constants='\n'.join(line for line in src.splitlines()
                        if line.startswith(('const evictHeadroom =','const evictBackgroundTrigger =')))
    target=next(line.strip() for line in src.splitlines() if line.strip().startswith('targetSize := int64(float64(i.evictThreshold)'))
    code='''
package main
import("encoding/json";"os";"sync/atomic")
type Printer struct{}
func(Printer)Printf(string,...any){}
type badgerIndex struct{
 evictThreshold uint64
 closed atomic.Bool
 evictCh chan struct{}
 printer Printer
 release chan struct{}
}
func(i *badgerIndex)evictIndexAndCache()error{<-i.release;return nil}
'''+constants+'\n'+function(src,'func (i *badgerIndex) maybeTriggerEviction')+'\n'
    code+='''
type Case struct{Limit uint64;Bytes int64;Active bool}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]string{}
 for _,c:=range cases{
  i:=&badgerIndex{evictThreshold:c.Limit,evictCh:make(chan struct{},1),release:make(chan struct{})}
  if c.Active{
   '''+target+'''
   if c.Bytes>targetSize{out=append(out,"CONTINUE")}else{out=append(out,"COMPLETE")}
  }else{
   i.maybeTriggerEviction(c.Bytes)
   // The worker cannot release the token until release closes.
   if len(i.evictCh)==1{out=append(out,"START")}else{out=append(out,"IDLE")}
   close(i.release)
  }
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    specs=[(100,0,False,'IDLE'),(100,90,False,'IDLE'),(100,91,False,'START'),
           (100,150,False,'START'),(100,79,True,'COMPLETE'),(100,80,True,'COMPLETE'),
           (100,81,True,'CONTINUE'),(1000,900,False,'IDLE'),
           (1000,901,False,'START'),(1000,801,True,'CONTINUE')]
    cases=[dict(Limit=l,Bytes=b,Active=a) for l,b,a,_ in specs]
    want=[w for *_,w in specs]
    actual=[retention_window(b,start_above=l*9//10,target_bytes=l*8//10,
                             active=a,complete=True) for l,b,a,_ in specs]
    compare('retention-watermarks','abfs.retention-watermark-decision',[ABFS,blob],code,
            'tools/transform/cache_retention.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


def configuration_application():
    with sqlite3.connect(':memory:') as db:
        db.executescript('CREATE TABLE state (observed TEXT, applied TEXT);'
                         "INSERT INTO state VALUES ('a','a');"
                         'CREATE TABLE config (value TEXT CHECK(value != \'invalid\'));'
                         "INSERT INTO config VALUES ('a');")
        with db:
            db.execute("UPDATE state SET observed='b'")
        try:
            with db:
                db.execute("UPDATE config SET value='invalid'")
                db.execute("UPDATE state SET applied='b'")
        except sqlite3.IntegrityError:
            pass
        assert db.execute('SELECT observed,applied FROM state').fetchone()==('b','a')
        assert db.execute('SELECT value FROM config').fetchone()==('a',)
        with db:
            db.execute("UPDATE config SET value='b'")
            db.execute("UPDATE state SET applied='b' WHERE observed='b' AND applied='a'")
        assert db.execute('SELECT observed,applied FROM state').fetchone()==('b','b')
        assert db.execute('SELECT value FROM config').fetchone()==('b',)
        with db:
            db.execute("UPDATE state SET observed='c'")
            assert db.execute("UPDATE state SET applied='b' WHERE observed='b' AND applied='a'").rowcount==0
        assert db.execute('SELECT observed,applied FROM state').fetchone()==('c','b')
    print('ABFS_CONFIG_OBSERVED_APPLIED_BOUNDARY PASS')


if __name__=='__main__':
    watermarks()
    configuration_application()
