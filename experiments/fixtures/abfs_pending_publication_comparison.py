"""Isolated provider-composition trial: publication, pending provenance and ack."""
import sqlite3
import tempfile
from pathlib import Path

from abfs_ninja_tree_comparison import ABFS, fetch, function, run_go


def pending_counts():
    blob='cdefd514da4f5aec692fe9bd4f4545e4f7ea0c7d'
    src=fetch('abfs',ABFS,'shared/cacheman/server/queues.go',blob)
    code='package main\nimport("sync";"encoding/json";"os")\ntype Hash string\n'
    code+=src[src.index('type PendingAddTracker struct'):]
    code=code.replace('entities.Hash','Hash')
    code+='''
func main(){
 var cases [][][2]string
 if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[][]bool{}
 for _,events:=range cases{
  tracker:=NewPendingAddTracker()
  row:=[]bool{}
  for _,e:=range events{
   switch e[0]{case "add":tracker.Add(Hash(e[1]));case "remove":tracker.Remove(Hash(e[1]));case "has":row=append(row,tracker.Has(Hash(e[1])))}
  }
  out=append(out,row)
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    cases=[
        [('has','a'),('add','a'),('has','a'),('remove','a'),('has','a')],
        [('add','a'),('add','a'),('remove','a'),('has','a'),('remove','a'),('has','a')],
        [('add','a'),('add','b'),('remove','a'),('has','b'),('has','a')],
        [('remove','a'),('has','a'),('add','a'),('has','a'),('remove','a'),('remove','a'),('has','a')],
    ]
    want=[[False,True,False],[True,False],[True,False],[False,True,False]]
    assert run_go(code,cases)==want
    actual=[]
    with sqlite3.connect(':memory:') as db:
        db.execute('CREATE TABLE pending (attempt INTEGER PRIMARY KEY, hash TEXT)')
        for events in cases:
            db.execute('DELETE FROM pending')
            row=[]
            for i,(op,key) in enumerate(events):
                if op=='add':
                    db.execute('INSERT INTO pending VALUES (?,?)',(i,key))
                elif op=='remove':
                    db.execute('DELETE FROM pending WHERE attempt=(SELECT min(attempt) FROM pending WHERE hash=?)',(key,))
                else:
                    row.append(bool(db.execute('SELECT 1 FROM pending WHERE hash=? LIMIT 1',(key,)).fetchone()))
            actual.append(row)
    assert actual==want
    print('ABFS_PENDING_REFERENCE_LIFETIME',len(cases),'PASS')


def publication_window():
    with tempfile.TemporaryDirectory() as tmp:
        p=Path(tmp)
        with sqlite3.connect(p/'index.db') as writer, sqlite3.connect(p/'index.db') as reader:
            writer.executescript('CREATE TABLE pending (attempt TEXT PRIMARY KEY, hash TEXT); CREATE TABLE ready (hash TEXT PRIMARY KEY);')
            def observe(key):
                if reader.execute('SELECT 1 FROM ready WHERE hash=?',(key,)).fetchone():
                    return 'registered'
                if reader.execute('SELECT 1 FROM pending WHERE hash=?',(key,)).fetchone():
                    return 'pending'
                return 'unclassified'
            (p/'untracked').write_bytes(b'payload')
            assert observe('untracked')=='unclassified'
            with writer:
                writer.execute('INSERT INTO pending VALUES (?,?)',('fetch-1','object'))
                writer.execute('INSERT INTO pending VALUES (?,?)',('fetch-2','object'))
            (p/'object').write_bytes(b'payload')
            assert observe('object')=='pending'
            with writer:
                writer.execute('DELETE FROM pending WHERE attempt=?',('fetch-1',))
            assert observe('object')=='pending'
            try:
                with writer:
                    writer.execute('INSERT INTO ready VALUES (?)',('object',))
                    writer.execute('DELETE FROM pending WHERE attempt=?',('fetch-2',))
                    raise RuntimeError('interrupted before commit')
            except RuntimeError:
                pass
            assert observe('object')=='pending'
            with writer:
                writer.execute('INSERT INTO ready VALUES (?)',('object',))
                writer.execute('DELETE FROM pending WHERE attempt=?',('fetch-2',))
            assert observe('object')=='registered'
            assert reader.execute('SELECT count(*) FROM ready').fetchone()==(1,)
            assert reader.execute('SELECT count(*) FROM pending').fetchone()==(0,)
    print('ABFS_PENDING_PUBLICATION_WINDOW PASS')


if __name__=='__main__':
    pending_counts()
    publication_window()
