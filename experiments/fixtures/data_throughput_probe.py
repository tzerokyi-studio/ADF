"""Local synthetic SQLite throughput experiment; not a production ETL engine."""
import json
import sqlite3
import statistics
import time

N = 30000


def trial(mode):
    with sqlite3.connect(':memory:') as db:
        db.executescript('CREATE TABLE source(id INTEGER PRIMARY KEY, ts INT, val INT);'
                         'CREATE TABLE raw(id INTEGER PRIMARY KEY, ts INT, val INT);'
                         'CREATE TABLE derived(id INTEGER PRIMARY KEY, ts INT, val INT);'
                         'CREATE TABLE manifest(batch TEXT PRIMARY KEY, n INT);')
        db.executemany('INSERT INTO source VALUES(?,?,?)',
                       ((i, i % 1000, i % 13) for i in range(N)))
        db.commit()
        start = time.perf_counter_ns()
        with db:
            if mode == 'row':
                for row in db.execute('SELECT id,ts,val FROM source WHERE id < ?', (N,)):
                    db.execute('INSERT INTO raw VALUES(?,?,?)', row)
                    if row[2] % 2 == 0:
                        db.execute('INSERT INTO derived VALUES(?,?,?)', (row[0], row[1], row[2]*3))
            elif mode == 'sql':
                db.execute('INSERT INTO raw SELECT id,ts,val FROM source WHERE id < ?', (N,))
                db.execute('INSERT INTO derived SELECT id,ts,val*3 FROM raw WHERE val % 2 = 0')
            else:
                raise ValueError(mode)
            db.execute('INSERT INTO manifest VALUES (?,?)', ('frozen', N))
        elapsed = time.perf_counter_ns() - start
        db.execute('INSERT INTO source VALUES(?,?,?)', (N, 0, 4))
        db.commit()
        def differences(a, b):
            return sum(db.execute('SELECT count(*) FROM ('+x+' EXCEPT '+y+')').fetchone()[0]
                       for x,y in ((a,b),(b,a)))
        assert differences(f'SELECT * FROM source WHERE id < {N}', 'SELECT * FROM raw') == 0
        assert differences(f'SELECT id,ts,val*3 FROM source WHERE id < {N} AND val % 2 = 0', 'SELECT * FROM derived') == 0
        assert db.execute('SELECT sum(n) FROM manifest').fetchone()[0] == N
        assert db.execute('SELECT count(*) FROM source s WHERE NOT EXISTS (SELECT 1 FROM raw r WHERE r.id=s.id)').fetchone()[0] == 1
        assert db.execute('SELECT max(ts) FROM source').fetchone() == db.execute('SELECT max(ts) FROM raw').fetchone()
        return elapsed / 1e6


def main():
    for mode in ('row','sql'):
        trial(mode)
    pairs = []
    for i in range(7):
        order = ('row','sql') if i % 2 == 0 else ('sql','row')
        result = {mode:trial(mode) for mode in order}
        pairs.append(result)
    print(json.dumps({'python':__import__('sys').version.split()[0], 'sqlite':sqlite3.sqlite_version,
                      'rows':N, 'pairs_ms':pairs,
                      'median_ms':{m:statistics.median(p[m] for p in pairs) for m in ('row','sql')},
                      'scope':'in-memory single-writer; write+transform+manifest commit; setup/readback excluded equally; all exact projection and tail checks passed'},indent=2))


if __name__ == '__main__':
    main()
