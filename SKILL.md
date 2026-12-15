---
name: promptforge3d
description: Create, modify, inspect, render, and export watertight 3D models in milliseconds with PromptForge3D, the AI-first pure-Rust headless modeling engine (CLI + MCP). Use for parametric parts, enclosures, flanges, brackets, gears, 3D-printing STL/3MF, CAD STEP, and GLB assets — no Blender, no GPU.
---

# PromptForge3D — headless 3D modeling for AI agents

One small Rust binary. You write a one-line pipe script; it returns a
watertight, manifold-checked part plus STL / GLB / STEP / 3MF / OBJ /
SVG blueprint / PNG preview.

## Fastest path (CLI)

```bash
promptforge3d spec            # compact language reference, read once
promptforge3d doctor          # self-test: eval, watertight, exports
promptforge3d preset flange   # ready-made scripts: flange|box-lid|l-bracket|gear

promptforge3d eval --strict --scene \
  --out part.glb --render preview.png --draw blueprint.svg <<'EOF'
units("mm")
flange = box(80, 50, 8) | bevel(vertical, 3) | cut(cyl(10, 20)) \
  | cut(cyl(3, 20), at=[(-32,-17,0), (-32,17,0), (32,-17,0), (32,17,0)])
EOF
```

Check the observation line: `WT=ok NM=0 B=0` means watertight,
zero non-manifold edges, zero boundary edges. `--scene` exports ALL
named parts together; without it only the last part is exported.

## MCP (preferred for iterative modeling)

```json
{
  "mcpServers": {
    "promptforge3d": {
      "command": "promptforge3d-mcp",
      "args": []
    }
  }
}
```

4 tools: `eval`, `inspect`, `tx`, `export`. The server is sandboxed to
its launch folder by default; pass `--sem-limite` only when the user
explicitly wants unrestricted filesystem access. Fuse build + render +
export into one `eval` call with `out: ["preview.png", "part.glb"]`
and `scene: true` for assemblies.

## Language in 30 seconds

- Primitives: `box cyl cone sphere torus pipe gear revolve extrude2d loft tube thread text3d`
- Pipe ops: `| add(x) | cut(x) | bevel(vertical, 3) | shell(2.5, open_top=true) | move(x,y,z) | rot(rx,ry,rz) | scale(s) | mirror(x) | array(n, step) | radial(n, r=) | mat("steel", color=(r,g,b), metallic=0.9, roughness=0.25)`
- Multi-hole in one call: `cut(cyl(3, 20), at=[(x1,y1,0), (x2,y2,0)])`
- Units: start with `units("mm")` for printing/CAD. Z is up.
- Cutting tools should overshoot the plate (taller cylinder than the
  plate thickness) to avoid coplanar-cap grazing.
- Errors teach the fix: `unknown function 'boxx' (did you mean 'box'?);
  fix: rename 'boxx' to 'box'`. Apply it and retry; do not re-read spec.
- Portuguese aliases work everywhere: `caixa cilindro esfera furo
  chanfro casca mover girar unir subtrair`, selectors `topo verticais
  todos`, `unidades("mm")`.

## Verify before you claim

1. `WT=ok NM=0 B=0` in the eval output (strict mode is the default).
2. Render a PNG and look at it for multi-part or visual work.
3. Export the format the user needs: STL/3MF print, STEP CAD, GLB web.

PromptForge3D is a GPL-3.0-or-later fork of
[Sculta](https://github.com/wrong-nebula/sculta); upstream scripts run
unchanged (`sculta` / `forja` binary aliases included).
