from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
from pathlib import Path
import tempfile
import threading
import unittest

from verified_stream import CHUNK,publish_verified_stream,verify_replayed_prefix


class BoundedReader(io.BytesIO):
    def read(self,n=-1):
        if not 0<=n<=CHUNK:
            raise AssertionError('unbounded read')
        return super().read(n)


class PublicationTests(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root=Path(tmp.name)
        self.dest=self.root/'object'
        self.data=b'abc'*100000
        self.sha=hashlib.sha256(self.data).hexdigest()

    def publish(self,reader,**kwargs):
        return publish_verified_stream(self.dest,reader,**(dict(size=len(self.data),
            sha256=self.sha,max_bytes=len(self.data))|kwargs))

    def test_bounded_stream_and_verified_reuse(self):
        self.assertEqual(self.publish(BoundedReader(self.data)),'published')
        self.assertEqual(self.dest.read_bytes(),self.data)
        class NoRead:
            def read(self,n):
                raise AssertionError('existing object should skip source')
        self.assertEqual(self.publish(NoRead()),'existing')
        self.assertEqual(list(self.root.iterdir()),[self.dest])

    def test_wrong_length_digest_and_budget_leave_no_output(self):
        for data in (self.data[:-1],self.data+b'x',b'x'*len(self.data)):
            with self.assertRaises(ValueError):
                self.publish(BoundedReader(data))
            self.assertEqual(list(self.root.iterdir()),[])
        with self.assertRaises(ValueError):
            self.publish(BoundedReader(self.data),max_bytes=1)

    def test_reader_failure_and_existing_conflict_preserved(self):
        class Broken:
            def read(self,n):
                raise OSError('source failed')
        with self.assertRaises(OSError):
            self.publish(Broken())
        self.assertEqual(list(self.root.iterdir()),[])
        self.dest.write_bytes(b'x'*len(self.data))
        with self.assertRaises(ValueError):
            self.publish(BoundedReader(self.data))
        self.assertEqual(self.dest.read_bytes(),b'x'*len(self.data))

    def test_no_follow_and_zero_bytes(self):
        target=self.root/'target'
        target.write_bytes(self.data)
        self.dest.symlink_to(target)
        with self.assertRaises(OSError):
            self.publish(BoundedReader(self.data))
        self.dest.unlink()
        self.assertEqual(self.publish(BoundedReader(b''),size=0,max_bytes=0,
            sha256=hashlib.sha256(b'').hexdigest()),'published')
        self.assertEqual(self.dest.read_bytes(),b'')

    def test_competing_identical_publishers(self):
        gate=threading.Barrier(2)
        class Racing(BoundedReader):
            def read(self,n=-1):
                if self.tell()==0:
                    gate.wait(timeout=5)
                return super().read(n)
        with ThreadPoolExecutor(max_workers=2) as pool:
            jobs=[pool.submit(self.publish,Racing(self.data)) for _ in range(2)]
            results=[job.result(timeout=10) for job in jobs]
        self.assertEqual(sorted(results),['existing','published'])
        self.assertEqual(self.dest.read_bytes(),self.data)
        self.assertEqual(list(self.root.iterdir()),[self.dest])


    def test_replayed_prefix_exact_and_short_reads(self):
        class Short(BoundedReader):
            def read(self,n=-1):
                return super().read(min(n,257))
        for offset in (0,1,CHUNK,CHUNK+1,len(self.data)):
            reader=Short(self.data)
            self.assertIs(verify_replayed_prefix(reader,Short(self.data[:offset]),
                          offset=offset,max_bytes=len(self.data)),reader)
            self.assertEqual(reader.tell(),offset)
            self.assertEqual(b''.join(iter(lambda:reader.read(CHUNK),b'')),self.data[offset:])

    def test_replayed_prefix_mismatch_and_invalid_length(self):
        for data,prefix,offset in [(b'abc',b'ax',2),(b'a',b'ab',2),
                                   (b'abc',b'a',2),(b'abc',b'ab',1),
                                   (b'abc',b'a',0)]:
            with self.subTest(data=data,prefix=prefix,offset=offset),self.assertRaises(ValueError):
                verify_replayed_prefix(BoundedReader(data),BoundedReader(prefix),
                                       offset=offset,max_bytes=3)
        with self.assertRaises(ValueError):
            verify_replayed_prefix(BoundedReader(b'abc'),BoundedReader(b'ab'),
                                   offset=2,max_bytes=1)
        self.assertEqual(list(self.root.iterdir()),[])
