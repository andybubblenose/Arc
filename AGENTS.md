# Arc — Developer Instructions

## Product

- Arc is a desktop environment for architectural and object design using sketches, exact B-rep/NURBS geometry, and future geometric and analytical nodes. Windows x64 is the first platform. The repository contains an early runnable ENV-001 prototype; remaining capabilities are specified in the documentation and tasks.
- The next implementation milestone covers a 3D viewport, camera, model placement, visual styles, tool API, Tape Measure, and OBJ/GLB exchange. Do not expand it into a complete BIM suite or Grasshopper equivalent.

## Requirements and workflow

- Read this file, `TASKS.md`, and relevant documentation before changes. Incorporate agreed chat refinements into tasks and specifications. Explain the consequences of material scope changes.
- `TASKS.md` is the single English-language ledger. Preserve IDs; use `TODO`, `IN_PROGRESS`, `BLOCKED`, `DEFERRED`, and `DONE` statuses and P0–P3 priorities. `DONE` requires satisfied acceptance criteria and recorded verification, not merely a placeholder.
- The user defines product behavior; the developer proposes technical solutions and explains benefits, drawbacks, and material limits plainly. Do not require the user to select implementation details.

## Architecture

- Baseline stack: Rust + Open CASCADE (OCCT) through a narrow C++ adapter, wgpu, and egui. Reuse existing libraries; do not build a CAD kernel. Validate build and interoperability in ENV-001; pin versions after that check.
- Separate document, geometry, rendering, camera/input, tools, UI, and format adapters. Document and geometry must not depend on UI/GPU. Future nodes use the same document commands as tools.
- B-rep/NURBS and imported meshes are distinct geometry types. Tessellation is a derived rendering cache, not authoritative CAD data. Analytical planes are valid; do not force every surface into NURBS.
- World calculations use f64, meters, a right-handed coordinate system, and Z up. Measurements and exports account for object transforms. Geometry tolerance is separate from UI rounding. Convert units and axes explicitly at format boundaries.
- Isolate unsafe code and FFI. C++ exceptions must not cross into Rust; return explicit errors and document ownership and destruction. Long operations must not block the UI.
- Initially, the API consists of internal Rust interfaces with no stable ABI promise. Register tools through metadata instead of tool-specific Toolbar branches.

## Defaults

- New project: a 0.5 m cube with its base on Z=0 and base center at the origin; white object (#FFFFFF), #D9D9D9 background, perspective view, and SketchUp navigation profile. The application has a top Menu, movable Toolbars that dock inside any of the four window edges, and narrow Panels that dock only to the left or right edge.
- Wireframe shows all edges, Hidden Line hides occluded edges, Shading uses smooth surface normals, and Flat Shading uses one normal per render triangle; both shaded styles show visible geometric edges on white surfaces. Geometric line weight is uniform in screen space; a surface must not cover half of its own edge. Material colors appear in a separate Materials mode. Display settings do not change geometry or assigned materials.
- All application UI, code/API identifiers, `AGENTS.md`, and `TASKS.md` are English. Maintain guides in `docs/ru` and `docs/en`; `README.md` remains bilingual with equivalent English and Russian blocks, English first.

## Verification and delivery

- Test measurements and transforms independently of rendering, scale/axis round trips, Save/Open, Undo/Redo, tool cancellation, and file errors. Match checks to change risk; validate documentation links and consistency rather than inventing tests.
- For the Cargo workspace, run `fmt`, `clippy`, `test`, and `build` through `scripts/arc.ps1`. Equivalent commands are `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo build --workspace`. The script sets process-local MSVC/OCCT/TBB/jemalloc paths without changing global PATH.
- After behavior changes, update both guide languages and `TASKS.md`. Report outcomes, checks performed, and remaining limits. Do not present planned features as implemented.
- Original code is Apache-2.0; third-party dependencies retain their terms. Check SDK/DLL licensing and redistribution before shipping. Never commit keys, tokens, local settings, third-party private models, or binary SDKs.
- Do not overwrite an existing remote repository or force-push without explicit agreement. Use the user's verified account and GitHub private email for commit authorship.
