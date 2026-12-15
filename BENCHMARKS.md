# Benchmarks — measured 2026-12-13, same machine, release builds

Reproduce: `./bench.sh [path-to-binary]` (21 runs, median, process start
included, flange preset eval + STL export, strict watertight mode).

## Binary size (bytes, exact)

| Binary | Bytes | vs upstream |
|---|---:|---:|
| Sculta upstream `sculta` (opt-level=3, thin LTO) | 4,106,288 | — |
| Forja3D `forja` (upstream profile + PT-BR layer) | 4,132,408 | +0.64% |
| **PromptForge3D slim (opt-level=z, fat LTO, panic=abort, stripped)** | **2,682,192** | **-34.7%** |
| PromptForge3D `--profile fast` (opt-level=3) | 4,133,288 | +0.66% |
| Sculta upstream `sculta-mcp` | 4,100,648 | — |
| **PromptForge3D `promptforge3d-mcp` slim** | **2,628,200** | **-35.9%** |

No UPX or packers. The size win is the build profile plus shipping
only the agent core (core/lang/cli/mcp; no print/cad/server/wasm
addons, benches, or launch assets in this repo: 128 files, ~3.1 MB
source tree).

## Flange eval + STL export (median of 21, incl. process start)

| Binary | Median |
|---|---:|
| Upstream profile (`forja`) | 11.3 ms |
| PromptForge3D `--profile fast` | 13.4 ms |
| PromptForge3D slim (default) | 17.5–18.1 ms |

Honest tradeoff: the slim binary is about a third smaller and a few
milliseconds slower per eval. Both are far below one agent turn; pick
per deployment. Headless Blender is ~953 MB by upstream's own figure,
so the slim binary is roughly 355x smaller than that stack.

## Agent context cost

| Item | Size |
|---|---:|
| `promptforge3d spec` (full language reference) | 2,124 chars (~530 tokens at chars/4) |
| MCP `tools/list` schema (4 tools) | 3,834 chars (~960 tokens) |
| Typo error, upstream (`boxx` -> full accepted-names dump) | 1,447 chars |
| Typo error, PromptForge3D (suggestion + fix line) | **128 chars (-91%)** |

## Correctness proof (this build)

- `promptforge3d doctor`: all OK (EN eval, PT-BR eval, upstream-script
  compat, watertight genus-5 flange, 7 export formats).
- Presets flange / box-lid / l-bracket / gear: all strict-eval
  watertight (`WT=ok NM=0 B=0`), exported STL/GLB/STEP/PNG/SVG.
- Tests: PT-BR aliases 4/4, language validation 37/37, MCP root
  sandbox 2/2, CLI help 2/2. The full upstream suite was not re-run
  for this fork; the geometry kernel is unchanged from upstream.
