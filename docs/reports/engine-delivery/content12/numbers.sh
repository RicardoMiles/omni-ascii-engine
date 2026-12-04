#!/bin/sh
# Usage: numbers.sh ASSETS_ROOT OUT_PREFIX  (ASSETS_ROOT has assets/scenes/*.json; run from the repo root)
R=$1
CLI=./target/release/omni-cli
D=docs/reports/engine-delivery/content12
echo "# churn (steps 100-106, the content11 measure; 90-150 longer window)"
python3 $D/churn.py $R/assets/scenes/lantern-lane.json 100 106 $CLI
python3 $D/churn.py $R/assets/scenes/lantern-lane.json 90 150 $CLI | sed 's/: .* mean/: mean/'
for s in lantern-lane hill-corner; do
  $CLI render $R/assets/scenes/$s.json --steps 120 --format json --out /tmp/num-$s.json
  python3 $D/fig_stats.py $R/assets/scenes/$s.json /tmp/num-$s.json
done
