#!/usr/bin/env python3
"""B4 numbers from the case_b_follow --state CSV.

Usage: b4_stats.py state.csv
Prints per-phase spacing, turn-rate maxima against the scene limits, hold/go
switches and the settle time after the leader stops.
"""
import csv
import statistics
import sys

ROVER_LIMIT, POD_LIMIT = 60.0, 90.0  # turn_rate_deg in case-b-drive.json
FOLLOW, BAND, HARD_MIN = 6.0, 0.75, 4.6

rows = list(csv.DictReader(open(sys.argv[1])))
f = lambda r, k: float(r[k])


def summary(sel, name):
    if not sel:
        return
    td = [f(r, "trail_dist") for r in sel]
    cd = [f(r, "centre_dist") for r in sel]
    print(f"{name:10s} steps {int(sel[0]['step']):4d}-{int(sel[-1]['step']):4d} "
          f"trail min {min(td):.3f} med {statistics.median(td):.3f} max {max(td):.3f} | "
          f"centre min {min(cd):.3f} max {max(cd):.3f}")


summary(rows, "all")
phases = []
for r in rows:
    if not phases or phases[-1][0] != r["phase"]:
        phases.append((r["phase"], []))
    phases[-1][1].append(r)
for name, sel in phases:
    summary(sel, name)

rmax = max(abs(f(r, "rover_turn_dps")) for r in rows)
pmax = max(abs(f(r, "pod_turn_dps")) for r in rows)
print(f"max turn dps: rover {rmax:.3f} (limit {ROVER_LIMIT}), pod {pmax:.3f} (limit {POD_LIMIT})")
print(f"max pod speed {max(f(r, 'pod_speed') for r in rows):.4f} (limit 3.5)")
cmin = min(f(r, "centre_dist") for r in rows)
print(f"min centre distance {cmin:.3f} (hard minimum {HARD_MIN}) -> {'OK' if cmin >= HARD_MIN else 'BELOW'}")

switches = [(int(b["step"]), b["mode"]) for a, b in zip(rows, rows[1:]) if a["mode"] != b["mode"]]
print(f"hold/go switches: {len(switches)} {switches}")

# settle: first step after the leader stops where, for the following 30 steps,
# trail distance is within FOLLOW +- BAND and pod heading changes < 0.5 deg.
stop = next((i for i, r in enumerate(rows) if r["phase"] == "stop"), None)
if stop is not None:
    end = next(i for i in range(stop, len(rows)) if rows[i]["phase"] != "stop")
    settled = None
    for i in range(stop, end - 30):
        win = rows[i:i + 30]
        ok = all(abs(f(r, "trail_dist") - FOLLOW) <= BAND for r in win)
        dh = max(f(r, "pod_yaw_deg") for r in win) - min(f(r, "pod_yaw_deg") for r in win)
        if ok and dh < 0.5:
            settled = i - stop + 30
            break
    print(f"leader stops at step {rows[stop]['step']}; settled after {settled} steps (limit 120)")
