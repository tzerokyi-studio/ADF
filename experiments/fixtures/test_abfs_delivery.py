"""Native isolated composition trial, not an object store implementation."""
import graphlib
import hashlib
import json
import sqlite3
import unittest

from keyed_rows import compare_keyed_rows


def encoded(name, links):
    return json.dumps([name, links],separators=(',',':')).encode()


def oid(data):
    return hashlib.sha256(data).hexdigest()


class DeliveryTrial(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.executescript("""
            PRAGMA foreign_keys=ON;
            CREATE TABLE objects(id TEXT PRIMARY KEY, payload BLOB NOT NULL);
            CREATE TABLE links(parent TEXT REFERENCES objects(id),
                ordinal INTEGER, child TEXT REFERENCES objects(id),
                PRIMARY KEY(parent,ordinal));
            CREATE TABLE refs(name TEXT PRIMARY KEY, root TEXT REFERENCES objects(id),
                generation INTEGER NOT NULL);
        """)
        self.src = {}
        self.leaf = self.source('leaf',[])
        self.left = self.source('left',[self.leaf,self.leaf])
        self.right = self.source('right',[self.leaf])
        self.root = self.source('root',[self.left,self.right])
        self.transfers = []

    def source(self,name,links):
        payload = encoded(name,links)
        key = oid(payload)
        self.src[key] = payload
        return key

    def links(self,key):
        payload = self.src[key]
        if oid(payload)!=key:
            raise ValueError('source identity mismatch')
        return json.loads(payload)[1]

    def order(self,root):
        graph = {}
        pending = [root]
        while pending:
            key = pending.pop()
            if key in graph:
                continue
            deps = self.links(key)
            graph[key] = deps
            pending.extend(deps)
        return list(graphlib.TopologicalSorter(graph).static_order())

    def accept(self,key,interrupt=False):
        payload = self.src[key]
        deps = self.links(key)
        with self.db:
            self.db.execute('INSERT OR IGNORE INTO objects VALUES (?,?)',(key,payload))
            for i,child in enumerate(deps):
                self.db.execute('INSERT OR IGNORE INTO links VALUES (?,?,?)',(key,i,child))
            if interrupt:
                raise RuntimeError('before commit')
        self.transfers.append(key)

    def publish(self,root,expected_generation):
        with self.db:
            if expected_generation == 0:
                cur = self.db.execute('INSERT OR IGNORE INTO refs VALUES (?,?,1)',('main',root))
            else:
                cur = self.db.execute('UPDATE refs SET root=?,generation=generation+1 WHERE name=? AND generation=?',
                                      (root,'main',expected_generation))
            if cur.rowcount != 1:
                raise ValueError('stale reference authority')

    def reconcile(self,root):
        reachable = self.db.execute("""
          WITH RECURSIVE walk(id) AS (SELECT ? UNION SELECT child
              FROM links JOIN walk ON parent=walk.id)
          SELECT objects.id,objects.payload FROM objects JOIN walk ON objects.id=walk.id
        """,(root,)).fetchall()
        expected = [(key,self.src[key]) for key in self.order(root)]
        result = compare_keyed_rows(expected,reachable)
        for key,_ in reachable:
            actual = self.db.execute('SELECT child FROM links WHERE parent=? ORDER BY ordinal',(key,)).fetchall()
            if [x[0] for x in actual] != self.links(key):
                raise AssertionError('link mismatch')
        return result

    def test_shared_child_once_and_reference_readback(self):
        for key in self.order(self.root):
            self.accept(key)
        self.publish(self.root,0)
        self.assertEqual(self.transfers.count(self.leaf),1)
        self.assertEqual(self.db.execute('SELECT COUNT(*) FROM links WHERE child=?',(self.leaf,)).fetchone()[0],3)
        actual = self.db.execute('SELECT root FROM refs WHERE name=?',('main',)).fetchone()[0]
        self.assertEqual(actual,self.root)
        result = self.reconcile(actual)
        self.assertEqual(result['expected_count'],4)
        self.assertEqual(result['missing']+result['unexpected']+result['changed'],[])

    def test_target_rejection_reopens_child_obligation(self):
        with self.assertRaises(sqlite3.IntegrityError):
            self.accept(self.left)
        with self.assertRaises(sqlite3.IntegrityError):
            self.publish(self.root,0)
        self.assertEqual(self.db.execute('SELECT COUNT(*) FROM objects').fetchone()[0],0)
        self.accept(self.leaf)
        self.accept(self.left)
        self.accept(self.right)
        self.accept(self.root)
        self.publish(self.root,0)
        self.assertEqual(self.reconcile(self.root)['missing'],[])

    def test_interrupt_and_lost_ack(self):
        self.accept(self.leaf)
        with self.assertRaises(RuntimeError):
            self.accept(self.left,interrupt=True)
        self.assertIsNone(self.db.execute('SELECT id FROM objects WHERE id=?',(self.left,)).fetchone())
        self.accept(self.left)
        self.accept(self.left)
        self.assertEqual(self.db.execute('SELECT COUNT(*) FROM objects WHERE id=?',(self.left,)).fetchone()[0],1)
        self.assertEqual(self.db.execute('SELECT COUNT(*) FROM links WHERE parent=?',(self.left,)).fetchone()[0],2)

    def test_incomplete_graph_and_cycle(self):
        self.src.pop(self.leaf)
        with self.assertRaises(KeyError):
            self.order(self.root)
        with self.assertRaises(graphlib.CycleError):
            list(graphlib.TopologicalSorter({'a':['b'],'b':['a']}).static_order())

    def test_stale_reference_replacement_refused(self):
        for key in self.order(self.root):
            self.accept(key)
        self.publish(self.root,0)
        self.publish(self.left,1)
        with self.assertRaises(ValueError):
            self.publish(self.right,1)
        self.assertEqual(self.db.execute('SELECT root,generation FROM refs').fetchone(),(self.left,2))
