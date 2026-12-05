"""Validate measured native feedback evidence. No synthetic PASS or screen capture.
The host application supplies actual geometry, interaction traces and renderer timings.
A passing report validates the supplied measurements, not their provenance.
"""
import math

SCHEMA = "tzaim/native-feedback@1"
def validate(data):
    errors = []
    def require(ok, message):
        if not ok:
            errors.append(message)
    def number(x):
        try:
            return type(x) in (int, float) and math.isfinite(x)
        except OverflowError:
            return False
    def size(x):
        return isinstance(x, list) and len(x) == 2 and all(number(n) and n > 0 for n in x)
    def rect(x):
        if not isinstance(x, list) or len(x) != 4 or not all(number(n) for n in x):
            raise ValueError("rect must contain four finite coordinates")
        if x[2] < x[0] or x[3] < x[1]:
            raise ValueError("inverted rect")
        return x
    def near(a,b,tol=0.6):
        return abs(a-b) <= tol
    if not isinstance(data, dict):
        return {"status":"NATIVE_EVIDENCE_REJECTED", "errors":["invalid measurement object"],
                "provenance_independently_verified":False}
    require(data.get("schema") == SCHEMA, "schema")
    require(data.get("capture_kind") == "native-desktop", "native desktop capture required")
    for key in ("revision", "backend", "platform", "capture_id"):
        require(isinstance(data.get(key),str) and bool(data[key].strip()), "missing "+key)
    try:
        nav=data["navigation"]
        for case in nav:
            c,i,l=map(rect,(case["capsule"],case["icon"],case["label"]))
            require(i[0]-c[0]>=11.4 and c[2]-l[2]>=11.4,"NAV_INSET")
            require(l[0]-i[2]>=7.4 or near(l[0],l[2]),"NAV_GAP")
            require(near((i[1]+i[3])/2,(c[1]+c[3])/2),"NAV_CENTER")
            require(i[1]>=c[1] and i[3]<=c[3] and l[0]>=i[2] and l[2]<=c[2],"NAV_OVERFLOW")
        require({(c["theme"], c["locale"]) for c in nav} ==
                {(t, l) for t in ("light", "dark") for l in ("ko", "en")}, "NAV_THEME_LOCALE")
        samples=data["sliders"]
        require({s["state"] for s in samples}>={"idle","hover","pressed","released","disabled"},"SLIDER_STATES")
        for s in samples:
            rail,fill,thumb,hit=map(rect,(s["rail"],s["fill"],s["thumb"],s["hit"]))
            fraction=s["fraction"]
            require(number(fraction) and 0<=fraction<=1,"SLIDER_FRACTION")
            w,h=thumb[2]-thumb[0],thumb[3]-thumb[1]
            require(w>0 and h>w and near(h/w,2,0.25) and w<=8 and h<=16,"SLIDER_THUMB")
            require(near(rail[3]-rail[1],4),"SLIDER_RAIL")
            require(near(fill[0],rail[0]) and near(fill[2]-fill[0],(rail[2]-rail[0])*fraction),"SLIDER_FILL")
            require(near((thumb[0]+thumb[2])/2,fill[2]),"SLIDER_CENTER")
            require(hit[0]<=thumb[0] and hit[1]<=thumb[1] and hit[2]>=thumb[2] and hit[3]>=thumb[3],"SLIDER_HIT")
            require(number(s["fill_contrast"]) and s["fill_contrast"]>=1.5,"SLIDER_FILL_CONTRAST")
        for mode in ("idle","pressed","released"):
            require(any(s["state"]==mode and near(s["fraction"],0.5,0.001) for s in samples),"SLIDER_SAME_VALUE_STATE")
        mid={k: [s for s in samples if s["state"] == k and near(s["fraction"],0.5,0.001)]
             for k in ("idle","pressed","released")}
        if all(mid.values()):
            def heights(rows):
                return [s["thumb"][3]-s["thumb"][1] for s in rows]
            idle, pressed, released = (heights(mid[k]) for k in ("idle","pressed","released"))
            require(max(pressed) < min(idle) and near(max(released), min(idle))
                    and near(min(released), max(idle)), "SLIDER_HOLD_RELEASE")
            hit = mid["idle"][0]["hit"]
            require(all(s["hit"] == hit for rows in mid.values() for s in rows), "SLIDER_HIT_STABLE")
        v=data["viewport"]
        require(number(v["radius"]) and v["radius"]>0 and isinstance(v["corner_clear"], list) and len(v["corner_clear"])==4 and all(x is True for x in v["corner_clear"]),"VIEWPORT_CORNERS")
        require(number(v["right_drag_projected_dx"]) and number(v["left_drag_projected_dx"]) and v["right_drag_projected_dx"]>0 and v["left_drag_projected_dx"]<0,"VIEWPORT_ORBIT")
        require(v["incremental_delta"] is True,"VIEWPORT_INCREMENTAL")
        w=data["window"]
        root=rect(w["root"]); slots=[rect(s) for s in w["caption_slots"]]
        require(len(slots)==3,"CHROME_COUNT")
        if slots:
            require(near(root[2]-slots[0][2],slots[0][1]-root[1]),"CHROME_EQUAL_CORNER_INSET")
            for a,b in zip(slots,slots[1:]):
                require(near(a[1],b[1]) and near(a[0]-b[2],4),"CHROME_PEERS")
        require(number(w["seam_color_delta"]) and 0<=w["seam_color_delta"]<=2,"CHROME_BACKGROUND_SEAM")
        grabs=w["first_press_trials"]
        require(len(grabs)>=10 and all(type(x["press_count"]) is int and x["press_count"]==1 and x["os_move_started"] is True for x in grabs),"CHROME_FIRST_PRESS")
        require(w["caption_excludes_grab"] is True and w["release_cleared"] is True,"CHROME_GRAB_OWNERSHIP")
        resize=w["resize"]
        times=resize["frame_ms"]
        if not isinstance(times,list) or len(times)<120 or not all(number(x) and x>0 for x in times):
            raise ValueError("need at least 120 measured positive resize frame times")
        p95=sorted(times)[math.ceil(len(times)*0.95)-1]
        require(p95<=33.34,"RESIZE_P95")
        require(max(times)<=100.0,"RESIZE_MAX")
        require(number(resize["final_settle_ms"]) and 0<=resize["final_settle_ms"]<=100
                and size(resize["last_render_size"]) and size(resize["final_size"])
                and resize["last_render_size"]==resize["final_size"],"RESIZE_FINAL_SIZE")
        duration=resize["duration_ms"]; rebuilds=resize["heavy_rebuilds"]
        require(number(duration) and duration>0 and type(rebuilds) is int and 0<=rebuilds<=math.ceil(duration/33)+1,"RESIZE_HEAVY_BUDGET")
        require(resize["backend"]==data["backend"],"RESIZE_BACKEND")
    except (KeyError,TypeError,ValueError,IndexError,ZeroDivisionError,OverflowError,AttributeError) as exc:
        errors.append("invalid or missing measurement: "+str(exc))
    return {"status":"NATIVE_EVIDENCE_REJECTED" if errors else "NATIVE_MEASUREMENTS_ACCEPTED",
            "errors":errors,"provenance_independently_verified":False}
