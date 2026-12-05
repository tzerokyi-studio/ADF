import copy
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from capability_lookup import read_catalog, resolve_effect, browse
from merge_shot import advance, OWNER


def fixture():
    m = dict(repository="fixture/repo", pr=1, source_ref="work", base_ref="main",
             head="a"*40, base="b"*40, retire_source=True)
    common = dict(repository=m["repository"], pr=m["pr"], evidence="fixture-observation")
    o = dict(pr=common | dict(head_repository=m["repository"], source_ref="work",
                             base_ref="main", head=m["head"], base=m["base"],
                             merged=False, state="open", draft=False, mergeable=True,
                             policy_pass=True, merge_authorized=True),
             ci=common | dict(head=m["head"], base=m["base"], coverage_complete=True, verdict="PASS"),
             landed=common | dict(merge_commit="c"*40, method="squash", parents=[m["base"]]),
             target=common | dict(ref="main", merge_commit="c"*40, head="c"*40, contains_merge=True),
             source=common | dict(ref="work", state="present", head=m["head"]),
             retirement=common | dict(ref="work", head=m["head"], policy_complete=True,
                 open_prs_complete=True, default_ref="main", protected_refs=["main"],
                 open_pr_refs=[], active_work_clear=True, coordination_bound=True,
                 delete_authorized=True, atomic_lease=True))
    return m,o


class MergeShotTests(unittest.TestCase):
    def test_discovery_existing_owner(self):
        c=read_catalog()
        e,a=resolve_effect(c,OWNER)
        self.assertEqual(e["id"],"transform.github-pr-delivery")
        self.assertEqual(a["symbol"],"advance")
        self.assertIn(e["id"], {x["id"] for x in browse(c,domain="git-github",role="Transform")["choices"]})
        self.assertNotIn("preset.gitster",c)

    def test_chain_and_no_early_done(self):
        m,o=fixture()
        self.assertEqual(advance(m,{})["next_effect"],"observe.github-pr-state")
        o["ci"]["verdict"]="UNKNOWN";o["ci"]["running"]=True
        self.assertEqual(advance(m,o)["status"],"WAIT")
        o["ci"]["verdict"]="PASS"
        r=advance(m,o); self.assertEqual(r["next_effect"],"transform.github-pr-delivery")
        self.assertFalse(r["close_allowed"])
        o["pr"].update(merged=True,merge_commit="c"*40,state="closed")
        o["target"]["contains_merge"]=False
        self.assertEqual(advance(m,o)["next_effect"],"observe.github-repository")
        o["target"]["contains_merge"]=True
        r=advance(m,o);self.assertEqual(r["payload"]["operation"],"delete-branch")
        self.assertFalse(r["close_allowed"])
        o["source"].update(state="absent")
        self.assertTrue(advance(m,o)["close_allowed"])

    def test_negative_controls(self):
        for field,key,value in [
            ("pr","head","d"*40),("pr","base","d"*40),("pr","draft",True),
            ("pr","merge_authorized",False),("pr","policy_pass",False),
            ("ci","head","d"*40),("ci","base","d"*40),("ci","coverage_complete",False),
            ("ci","verdict","FAIL")]:
            m,o=fixture();o[field][key]=value
            r=advance(m,o)
            self.assertFalse(r["close_allowed"])
            self.assertNotEqual(r["next_effect"],"transform.github-pr-delivery")
        for field,key,value in [
            ("source","head","d"*40),("source","state","unknown"),
            ("retirement","open_pr_refs",["work"]),("retirement","protected_refs",["work"]),
            ("retirement","default_ref","work"),("retirement","active_work_clear",False),
            ("retirement","coordination_bound",False),("retirement","delete_authorized",False),
            ("retirement","atomic_lease",False),("retirement","open_prs_complete",False)]:
            m,o=fixture();o["pr"].update(merged=True,merge_commit="c"*40)
            o[field][key]=value;r=advance(m,o)
            self.assertFalse(r["close_allowed"])
            self.assertNotEqual(r.get("payload",{}).get("operation"),"delete-branch")

    def test_ci_recovery_returns_to_original_merge_scope(self):
        m,o=fixture()
        o["ci"]["verdict"]="FAIL"
        r=advance(m,o)
        self.assertEqual(r["status"],"REPAIR")
        self.assertEqual(r["next_effect"],"observe.github-actions")
        self.assertEqual(r["payload"]["recovery_event"],"fail")
        self.assertEqual(r["payload"]["head"],m["head"])
        self.assertEqual(r["payload"]["base"],m["base"])
        self.assertFalse(r["close_allowed"])
        o["pr"]["head"]="d"*40
        self.assertEqual(advance(m,o)["status"],"BLOCKED")
        m["head"]="d"*40
        r=advance(m,o)
        self.assertEqual(r["next_effect"],"observe.github-actions")
        self.assertEqual(r["payload"]["head"],m["head"])
        o["ci"].update(head=m["head"],verdict="UNKNOWN",running=True)
        self.assertEqual(advance(m,o)["status"],"WAIT")
        o["ci"].update(verdict="PASS",running=False)
        r=advance(m,o)
        self.assertEqual(r["next_effect"],"transform.github-pr-delivery")
        self.assertEqual(r["payload"]["expected_head"],m["head"])
        self.assertFalse(r["close_allowed"])

    def test_retirement_provider_recovery_is_not_terminal(self):
        m,o=fixture()
        o["pr"].update(merged=True,merge_commit="c"*40)
        safety=o["retirement"]
        safety["atomic_lease"]=False
        def route(state, **extra):
            return dict(repository=m["repository"], pr=m["pr"], ref=m["source_ref"],
                        head=m["head"], evidence="fixture-route", state=state, **extra)
        r=advance(m,o)
        self.assertEqual((r["status"],r["payload"]["route"]),("RECOVER","connector"))
        safety["routes"]={"connector":route("UNAVAILABLE")}
        r=advance(m,o)
        self.assertEqual(r["payload"]["route"],"local_git")
        safety["routes"]["local_git"]=route("UNAVAILABLE")
        r=advance(m,o)
        self.assertEqual((r["next_effect"],r["payload"]["route"]),
                         ("preset.context-handoff","owner_runner"))
        safety["routes"]["owner_runner"]=route("READY",authorized=True,atomic_lease=True,
                                                coordination_bound=False)
        self.assertEqual(advance(m,o)["status"],"RECOVER")
        safety["routes"]["owner_runner"]["coordination_bound"]=True
        r=advance(m,o)
        self.assertEqual(r["payload"]["operation"],"delete-branch")
        self.assertEqual(r["payload"]["route"],"owner_runner")
        self.assertFalse(r["close_allowed"])
        safety["delete_authorized"]=False
        self.assertEqual(advance(m,o)["status"],"BLOCKED")
        safety["delete_authorized"]=True
        safety["routes"]["owner_runner"]=route("ROUTE_DENIED")
        self.assertEqual(advance(m,o)["status"],"BLOCKED")

    def test_bound_host_continues_repair_merge_and_route_recovery(self):
        m,o=fixture()
        o["ci"]["verdict"]="FAIL"
        o["retirement"]["atomic_lease"]=False
        operations=[]
        def perform(r, mission, observed):
            operations.append((r["status"],r["payload"].get("operation")))
            if r["status"]=="REPAIR":
                mission["head"]="d"*40
                observed["pr"]["head"]=mission["head"]
                observed["source"]["head"]=mission["head"]
                observed["retirement"]["head"]=mission["head"]
                return dict(mission=mission,observed=observed,rebind_authorized=True)
            if r["next_effect"]=="observe.github-actions":
                observed["ci"].update(head=mission["head"],verdict="PASS")
            elif r["next_effect"]=="transform.github-pr-delivery":
                observed["pr"].update(merged=True,merge_commit="c"*40,state="closed")
            elif r["status"]=="RECOVER":
                route=r["payload"]["route"]
                common=dict(repository=mission["repository"],pr=mission["pr"],
                            ref=mission["source_ref"],head=mission["head"],evidence="fixture-route")
                observed["retirement"].setdefault("routes",{})[route]=common | (
                    dict(state="READY",authorized=True,atomic_lease=True,coordination_bound=True)
                    if route=="owner_runner" else dict(state="UNAVAILABLE"))
            elif r["payload"].get("operation")=="delete-branch":
                self.assertEqual(r["payload"]["route"],"owner_runner")
                self.assertEqual(r["payload"]["expected_head"],"d"*40)
                observed["source"]["state"]="absent"
            else:
                self.fail(str(r))
            return dict(mission=mission,observed=observed)
        done=advance(m,o,perform=perform,max_steps=10)
        self.assertTrue(done["close_allowed"])
        self.assertEqual(done["status"],"CLOSE")
        self.assertEqual(operations,[("REPAIR",None),("ADVANCE",None),("ADVANCE",None),
                                     ("RECOVER","resolve-retirement-route"),
                                     ("RECOVER","resolve-retirement-route"),
                                     ("RECOVER","resolve-retirement-route"),
                                     ("ADVANCE","delete-branch")])
        self.assertEqual(m["head"],"a"*40)
        self.assertEqual(o["ci"]["verdict"],"FAIL")

    def test_bound_host_never_converts_missing_progress_to_pass(self):
        m,o=fixture()
        r=advance(m,o,perform=lambda d,m,o:dict(mission=m,observed=o),max_steps=4)
        self.assertEqual(r["status"],"PARTIAL")
        self.assertFalse(r["close_allowed"])
        self.assertEqual(r["steps"],1)
        self.assertEqual(r["next_effect"],"observe.github-pr-state")
        def lost(d,m,o):
            raise OSError("fixture lost response")
        r=advance(m,o,perform=lost,max_steps=4)
        self.assertFalse(r["close_allowed"])
        self.assertEqual(r["next_effect"],"observe.github-pr-state")
        merged=copy.deepcopy(o)
        merged["pr"].update(merged=True,merge_commit="c"*40)
        r=advance(m,merged,perform=lost,max_steps=4)
        self.assertFalse(r["close_allowed"])
        self.assertEqual(r["next_effect"],"observe.github-repository")
        self.assertNotIn("source",r["observed"])
        r=advance(m,o,perform=lambda d,m,o:dict(mission=m|{"head":"d"*40},observed=o),
                  max_steps=4)
        self.assertEqual(r["status"],"BLOCKED")
        self.assertFalse(r["close_allowed"])
        r=advance(m,o,perform=lambda d,m,o:dict(mission=m,observed=o|{"new":True}),max_steps=1)
        self.assertEqual(r["status"],"PARTIAL")
        self.assertFalse(r["close_allowed"])

    def test_landed_base_drift(self):
        m,o=fixture()
        o["pr"].update(merged=True,merge_commit="c"*40,base="d"*40,state="closed")
        o["landed"]["parents"]=["d"*40]
        r=advance(m,o)
        self.assertEqual(r["status"],"BLOCKED")
        self.assertFalse(r["close_allowed"])
        o["source"]["state"]="absent"
        self.assertFalse(advance(m,o)["close_allowed"])
        del o["landed"]
        self.assertEqual(advance(m,o)["next_effect"],"observe.github-repository")
        self.assertFalse(advance(m,o)["close_allowed"])

    def test_actual_disposable_git_squash_and_lease(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);remote=root/"bare.git";local=root/"local"
            env=os.environ.copy()
            env.update(GIT_CONFIG_NOSYSTEM="1",GIT_CONFIG_GLOBAL=os.devnull,
                       GIT_AUTHOR_NAME="Fixture",GIT_AUTHOR_EMAIL="fixture@example.invalid",
                       GIT_COMMITTER_NAME="Fixture",GIT_COMMITTER_EMAIL="fixture@example.invalid")
            def git(*args,cwd=root,check=True):
                return subprocess.run(["git",*args],cwd=cwd,env=env,check=check,capture_output=True,text=True)
            def g(*args,check=True):return git(*args,cwd=local,check=check)
            def sha(ref):return g("rev-parse",ref).stdout.strip()
            git("init","--bare",str(remote))
            git("init","-b","main",str(local))
            (local/"base.txt").write_text("base")
            g("add","base.txt");g("commit","-m","base");base=sha("HEAD")
            g("remote","add","origin",str(remote));g("push","origin","main")
            g("switch","-c","work");(local/"feature.txt").write_text("feature")
            g("add","feature.txt");g("commit","-m","feature");head=sha("HEAD")
            g("push","origin","work");g("switch","main")
            m,o=fixture();m.update(head=head,base=base)
            o["pr"].update(head=head,base=base);o["ci"].update(head=head,base=base)
            o["source"]["head"]=head;o["retirement"]["head"]=head
            r=advance(m,o);self.assertEqual(r["payload"]["expected_head"],head)
            g("merge","--squash",head);g("commit","-m","squash fixture");merge=sha("HEAD")
            g("push","origin","main")
            self.assertNotEqual(head,merge)
            self.assertNotEqual(g("merge-base","--is-ancestor",head,merge,check=False).returncode,0)
            o["pr"].update(merged=True,merge_commit=merge,state="closed")
            parents=g("show","-s","--format=%P",merge).stdout.split()
            o["landed"].update(merge_commit=merge,parents=parents)
            target=git("--git-dir",str(remote),"rev-parse","refs/heads/main").stdout.strip()
            o["target"].update(merge_commit=merge,head=target,contains_merge=(
                g("merge-base","--is-ancestor",merge,target,check=False).returncode==0))
            r=advance(m,o);self.assertEqual(r["payload"]["operation"],"delete-branch")
            bad=g("push","--force-with-lease=refs/heads/work:"+"f"*40,"origin",":refs/heads/work",check=False)
            self.assertNotEqual(bad.returncode,0)
            g("push","--force-with-lease=refs/heads/work:"+r["payload"]["expected_head"],
              "origin",":refs/heads/work")
            self.assertFalse(advance(m,o)["close_allowed"])
            self.assertEqual(g("ls-remote","--heads","origin","refs/heads/work").stdout,"")
            o["source"].update(state="absent")
            self.assertTrue(advance(m,o)["close_allowed"])
            self.assertEqual(g("ls-remote","--heads","origin","refs/heads/main").stdout.split()[0],merge)


if __name__ == "__main__":
    unittest.main()
