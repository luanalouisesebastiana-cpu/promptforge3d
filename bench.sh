#!/usr/bin/env bash
# Reproducible PromptForge3D benchmark: binary size + flange eval time.
# Usage: ./bench.sh [path-to-binary]
set -euo pipefail
BIN="${1:-target/release/promptforge3d}"
echo "binary: $BIN"
echo "bytes:  $(stat -c%s "$BIN")"
"$BIN" preset flange > /tmp/pf3d-flange.pf3d
python3 - "$BIN" <<'PY'
import subprocess, statistics, sys, time
bin_ = sys.argv[1]
times = []
for _ in range(21):
    t0 = time.perf_counter()
    subprocess.run([bin_, "eval", "--strict", "--out", "/tmp/pf3d-flange.stl", "/tmp/pf3d-flange.pf3d"],
                   check=True, capture_output=True)
    times.append((time.perf_counter() - t0) * 1000)
print(f"flange eval+export STL: median {statistics.median(times):.1f} ms  min {min(times):.1f} ms  (21 runs, incl. process start)")
PY
echo "spec chars: $("$BIN" spec | wc -c)"
