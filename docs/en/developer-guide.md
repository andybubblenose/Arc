# Developer guide

[Русский](../ru/developer-guide.md) · [Home](../../README.md) · [Instructions](../../AGENTS.md)

**Status:** the Cargo workspace, source document model, reversible document commands, internal tool API, Tape Measure, application Menu/persistent four-edge Toolbar foundations, and early M1 prototype are implemented. Builds, FFI, exact geometry, stable document IDs/transforms/materials, Undo/Redo, tool lifecycle/input routing/snapping, Menu commands/shortcuts/scaling, Toolbar layout/docking/persistence, topological-edge extraction, camera math, and four visual styles have automated checks; a runtime smoke confirms the DirectX 12 window and viewport. Menu backends beyond New/Help, native Save/Open, CI, and an installer are not implemented yet.

## Technology decisions

| Component | Choice | Benefits and costs |
|---|---|---|
| Application | Rust | Ownership control and modularity; CAD library integration needs FFI |
| Exact geometry | Open CASCADE, C++ adapter | Existing B-rep/NURBS, tessellation and operations; more complex builds, ownership and error handling |
| GPU | wgpu | Portable graphics API; CAD styles, picking and rendering cache remain application work |
| UI | egui with a native host; `egui_dock` 0.18.0 candidate for Panels | Built-in menus and drag-and-drop cover Menu/Toolbar composition; Panel docking is reusable, but Arc must enforce left/right-only hosts and validate persisted layouts |
| 3DM | openNURBS, later | Geometry exchange without an installed Rhino dependency; not a complete modeling kernel |
| IFC | IfcOpenShell, later | Existing IFC reading and geometry processing; needs alignment with document geometry and BIM structure |

The ENV-001 baseline is integrated and pinned: Rust 1.100.0 MSVC, OCCT 7.9.3, eframe/egui 0.33.3, and wgpu 27.0.1 with DirectX 12. Truck was considered as a Rust CAD kernel; it is not selected as the primary kernel without verifying required operation coverage. See [research](research.md) for sources and limitations and [THIRD_PARTY.md](../../THIRD_PARTY.md) for licenses.

## Modules and data

```text
Menu / Toolbars ──> ToolRegistry / active Tool ──> DocumentCommand
Panels ───────────> PanelRegistry / panel state
Input ────────> NavigationProfile ──────────> Camera
                         Document (IDs, geometry refs, transforms, materials)
                           │            │                │
                    GeometryBackend  FormatAdapter   Native project I/O
                           │
                      OCCT adapter
                           │ tessellation + topology mapping
                    Render cache ──> wgpu viewport + tool overlay
```

The `arc-document` crate depends only on `arc-geometry` and math types; it does not import UI/GPU types. It owns monotonic stable object/material IDs, f64 affine transforms, basic opaque materials, and distinct exact B-rep/NURBS or source-mesh geometry. Display meshes are derived copies and never replace the exact OCCT shape. Document and per-object revisions provide cache keys; IDs are not reused after deletion. Persistent edge/face references across topology-changing operations still need a separate future-node solution.

The Menu dispatches shared application commands; unavailable commands are disabled. `ToolRegistry` is the immutable source of tool metadata, while `ToolbarLayout` stores user Toolbar IDs, names, visibility, placement, ordered tool-ID references, screen-tip visibility, and the uniform small/large button choice. Main Toolbar is a read-only registry catalog separated by category; user Toolbars are editable views. Following the official SketchUp Windows interaction pattern, Toolbars/Options tabs expose visibility, New/Rename/Delete/Reset/Reset All, screen tips, and button size. One compact host is created for each occupied edge, so multiple docked bars no longer reserve separate full-edge panels; names appear only on floating windows. A separate move payload converts a dotted-handle drop within 48 logical pixels of the window boundary into the nearest edge placement; other drops become floating. eframe stores the layout under a versioned RON key; restoration validates IDs, names, coordinates, options, and tool references, then falls back safely when data is unreadable. `PanelRegistry` and persisted `PanelLayout` remain separate because Panels contain interfaces rather than tools. The planned Panel prototype uses two Arc-owned side hosts around the viewport and `egui_dock` inside them; restored layouts are repaired so no Panel can occupy top, bottom, or viewport center. Toolbars do not use the panel docking tree.

`StatusBarContent` is a renderer-independent UI model populated by `arc-app` from the active `ToolDescriptor`, preview labels, and application error state. `OperationProgress` and `StatusBarResult::cancel_requested` form the future asynchronous IO boundary; no progress bar is shown without a real operation. Numeric Measurements input needs a separate tool-input command contract and is intentionally not emulated by mutating preview text.

Calculations use meters, f64, and right-handed Z-up coordinates. GPU data can be camera-relative when needed without reducing document precision. Geometry-operation tolerance, tessellation quality, and dimension display rounding are separate parameters. Basic M1 measurement checks target an absolute tolerance of 1e-6 m; this is not a universal CAD-operation accuracy promise.

Focal length uses a horizontal 36 mm sensor: `horizontal_fov = 2 * atan(36 / (2 * focal_mm))`; vertical FOV follows from aspect ratio. Input must be finite and positive; the M1 working range is 5–1000 mm. Initial focal length is 35 mm. Clipping adapts to the scene; changing focal length does not move the camera.

## Initial implementation and builds

Windows x64, rustup, MSVC C++ Build Tools, and the Windows 11 SDK are required. CMake 4.4.2 was checked in the development environment and will support later native dependencies; the current narrow OCCT adapter is compiled by the `cc` crate. Run from the project root:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\arc.ps1 test
.\run-arc.cmd
```

Setup downloads official OCCT 7.9.3 binaries and only the required TBB/jemalloc content into `.tools`, verifies pinned SHA-256 values, and does not change global settings. `environment.ps1` finds MSVC through vswhere, adjusts PATH only for the current process, and accepts an explicit `OCCT_ROOT`. Replacing OCCT manually requires a compatible SDK layout and a complete verification run.

The workspace separates `arc-geometry` (C++/OCCT FFI and exact shapes), `arc-document` (authoritative objects, geometry references, transforms, materials, settings, revisions, and command history), `arc-tools` (registry metadata/factories, lifecycle, input routing, source-vertex snapping, previews, Tape Measure, and command queue), `arc-ui` (shared application commands, Menu, shortcuts, project title, and availability), `arc-scene` (derived CPU display scene and picking), `arc-viewport` (camera, input profiles, wgpu renderer), and `arc-app` (egui host and command dispatch). Disabled Menu items remain present but cannot dispatch, so specification does not masquerade as working functionality. `arc-tools` depends on document and math types, not UI or GPU crates; it receives pointer rays/projection data and emits renderer-independent preview primitives. Exact snaps use OCCT topological vertices; mesh snaps use source positions. Derived opaque triangles are used only for occlusion, while measurement uses f64 world positions after object transforms. The current snap service scans source vertices and derived triangles synchronously on pointer events; this is deliberately simple for the one-object prototype and needs a scene-level spatial cache before large models. The current cube/NURBS prototype is created through `arc-document`; multi-object scene extraction follows with placement. The bridge catches C++ exceptions internally; Rust owns opaque handles. Surface tessellation, OCCT nodal normals, and sampled topological edge curves are separate derived display caches. Regular Shading consumes face-local nodal normals; Flat Shading builds a second vertex buffer with one geometric normal per triangle. Hidden Line and both shaded styles use OCCT polygonal hidden-line removal to split topological edges into visible intervals. The HLR projector normal points from the target plane toward the observer; a regression test verifies that a front view returns the cube face nearest the camera. The viewport projects those intervals and uses `lyon_tessellation` to build uniform 2 px screen-space triangle strokes. This replaces custom depth offsets, depth-neighborhood heuristics, and hand-written stroke expansion. HLR currently runs synchronously for each camera update; VIEW-004 tracks caching and background recomputation for larger models.

The prototype runs from source and resolves DLLs from `.tools`; it is not a distributable package. REL-001 must place permitted DLLs and notices beside the application so end users do not need Rust or CAD SDK installations.

## Document and errors

The native project needs a schema version, manifest, source shapes/meshes, materials, transforms and camera. Reading validates versions and resource limits before replacing the open document. Write to a temporary sibling file and atomically replace the destination; failure preserves the original. Unsupported newer versions produce a clear error rather than a partial load.

`arc-document` implements a reversible command history. Transform commands retain the prior transform; group insert/import and delete commands move authoritative objects into and out of the document while preserving stable IDs and exact OCCT ownership. Every command validates before mutation, a failed command is absent from history, a new edit clears Redo, and an unconfirmed preview never submits a command. Long jobs will report progress and support cancellation; results must be checked against the document revision. The UI receives structured errors without crashing.

OBJ/GLB exporters account for world transforms and explicitly convert axes/units. Report discarded properties. Do not present mesh export as NURBS or BIM preservation. Native Save/Open is separate from exchange.

## Verification and release

- CPU: 0.5 m cube edge, √0.75 m diagonal, zero measurement, rotation/translation/nonuniform scale, snapping and tolerances.
- Integration: import → placement → Undo/Redo, OBJ/GLB scale/axis/color round trips, invalid files without scene changes, Save/Open and save failures.
- UI: camera gestures, cancellation and focus loss, navigation between measurement clicks, styles, keyboard Menu operation, Toolbar drag/reorder/remove and all four dock edges, Panel left/right-only docking, resize/DPI and persisted-layout recovery.
- Implemented checks: `scripts/arc.ps1 fmt`, `clippy`, `test`, and `build`. Tests cover document IDs/types/transforms/materials/tolerances, atomic command failure and cancellation, transform/import/delete Undo/Redo, preservation of stable IDs and exact source geometry, tool registration/lifecycle/error cleanup/input priority/selection/command dispatch, CAD and mesh source-vertex snapping, transformed coordinates, occlusion, reference revalidation, Tape Measure cancellation and navigation, Menu availability/shared shortcuts/text focus/unsaved marker and 1×/1.5×/2× layout, Toolbar lifecycle/copy/move/reorder/remove/placement/options/missing IDs and compact four-edge host rendering, exact cube topology/volume, invalid FFI inputs, a rational NURBS surface, picking, camera math, input mappings, and offscreen cube/NURBS rendering through DirectX 12. Windows CI must receive the same dependencies as local builds.
- Release: fixed performance fixture with GPU/CPU details, clean-Windows smoke test, dependency/DLL notices and working guides in both languages.

Never invent test results. At the documentation stage, check links, task structure, language equivalence, and absence of false claims about implemented features.

## Git and licenses

The default branch is main. Commits use the user's verified identity and GitHub private email configured locally for this repository. Do not modify global Git settings. Public publication of Arc is authorized; do not overwrite an existing repository with the same name.

Original code is Apache-2.0. OCCT and other dependencies retain their own terms: Arc's permissive license does not change library licenses. Before distribution, record versions, licenses, notices and redistribution permissions. Do not include SKP SDK files in Git without reviewing terms. Keys, local settings and private models are excluded through .gitignore.
