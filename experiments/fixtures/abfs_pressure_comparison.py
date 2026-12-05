"""Compare the pinned Ninja pressure predicate on finite fresh observations."""
from pathlib import Path
from abfs_ninja_tree_comparison import NINJA, fetch, function, run_go, compare
from resource_window import pressure_gate


def main():
    blob='08a421c3ee5d2ad5ea7ab48be2657ce5ea8f4781'
    src=fetch('ninja-go',NINJA,'build/monitor.go',blob)
    code='''
package main
import("encoding/json";"os")
type Value float64
func(v Value)Load()float64{return float64(v)}
type SchedMonitor struct{cpuPSI,ioPSI,memPSI float64;currentCPU,currentIO,currentMem Value}
'''
    code+=function(src,'func (m *SchedMonitor) underPressure')
    code+='''
type Case struct{Limits,Values [3]float64}
func main(){
 var cases []Case;if err:=json.NewDecoder(os.Stdin).Decode(&cases);err!=nil{panic(err)}
 out:=[]bool{}
 for _,c:=range cases{
  m:=SchedMonitor{c.Limits[0],c.Limits[1],c.Limits[2],Value(c.Values[0]),Value(c.Values[1]),Value(c.Values[2])}
  out=append(out,m.underPressure())
 }
 if err:=json.NewEncoder(os.Stdout).Encode(out);err!=nil{panic(err)}
}
'''
    rows=[([50,20,70],[0,0,0],False),([50,20,70],[49,19,69],False),
          ([50,20,70],[50,0,0],True),([50,20,70],[0,20,0],True),
          ([50,20,70],[0,0,70],True),([50,20,70],[99,99,99],True),
          ([0,20,70],[100,19,69],False),([0,0,0],[100,100,100],False),
          ([100,100,100],[100,0,0],True)]
    cases=[dict(Limits=l,Values=v) for l,v,_ in rows]
    want=[w for _,_,w in rows]
    actual=[pressure_gate(dict(zip(('cpu','io','memory'),l)),
            dict(zip(('cpu','io','memory'),[(10,x) for x in v])),now=10,max_age=1)['state']=='PAUSE'
            for l,v,_ in rows]
    compare('pressure-threshold','ninja.resource-pressure-threshold',[NINJA,blob],code,
            'tools/verify/resource_window.py',cases,want,run_go(code,cases),actual,grader_path=Path(__file__))


if __name__=='__main__':
    main()
