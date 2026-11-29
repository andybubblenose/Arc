# Arc — Tasks

This is the single requirements and delivery ledger. IDs are permanent. `DONE` requires satisfied acceptance criteria and recorded verification; a placeholder is not complete.

Stages: `M0` preparation, `M1` first working release, `M2` exchange and extension, `Future` later capabilities.

Priorities: `P0` current work or blocker, `P1` required M1 scope, `P2` important follow-up, `P3` deferred work or research.

Statuses: `TODO` · `IN_PROGRESS` · `BLOCKED` · `DEFERRED` · `DONE`.

Sizes: `S` small, `M` medium, `L` large, `XL` major milestone. Size is relative effort, not a delivery estimate.

## Preparation

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| PREP-001 | P0 | M0 | DONE | S | Maintain developer instructions, English task ledger, bilingual guides and README, Apache-2.0, and `.gitignore`; verify links and requirement coverage. | — |
| PREP-002 | P0 | M0 | DONE | S | Use Git `main`, verified authorship, and the public personal GitHub/Arc repository; verify anonymous access and never overwrite an existing repository. | PREP-001; sign-in |

## 3D environment and camera

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| ENV-001 | P0 | M1 | DONE | L | Windows window, exact 0.5 m cube, #D9D9D9 background, Orbit/Pan/Zoom/Focal Length/Fit All; Rust/MSVC/CMake and OCCT setup, rational NURBS fixture, pinned versions. | PREP-001 |
| CAM-001 | P0 | M1 | DONE | M | Separate camera actions from bindings; SketchUp profile, picked orbit pivot, cursor zoom, and temporary navigation that preserves the active tool. Verify no pivot jump; verify Tape Measure state with TOOL-001. | ENV-001 |
| CAM-002 | P0 | M1 | DONE | M | Perspective/orthographic projection, Top/Front/Right/Iso views, focal length/FOV, clipping, and Fit All for empty and distant scenes. | CAM-001 |
| CAM-003 | P3 | M2 | DEFERRED | M | Revit, Blender, and Rhino navigation profiles plus rebinding; verify controls, zoom, and orbit behavior against official guides. | CAM-001 |

## Kernel and document

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| CORE-001 | P0 | M1 | DONE | L | Document model with stable IDs, B-rep/NURBS or mesh geometry, transforms, and materials; f64, meters, Z-up, and explicit tolerance. Document is UI/GPU-independent and retessellation preserves exact source geometry. | ENV-001 |
| CORE-002 | P0 | M1 | DONE | M | Document commands and Undo/Redo; import, transform, and delete undo atomically, and a cancelled tool leaves no changes. | CORE-001 |
| CORE-003 | P1 | M1 | TODO | L | Versioned native format with New/Open/Save/Save As; preserve geometry, transforms, materials, and camera. Use atomic writes, version checks, and an unsaved-close warning. | CORE-001, CORE-002 |
| CORE-004 | P1 | M1 | TODO | M | Object clipboard commands for Copy, Cut, Paste, and Paste in Place. Preserve geometry, materials, hierarchy, and transforms while assigning new stable IDs. Copy does not mutate the document; Cut deletes atomically after copying; Paste starts a placement preview; Paste in Place retains source world transforms. Cancel leaves no changes and each completed Cut/Paste is one Undo step. | CORE-001, CORE-002, OBJ-001 |
| OBJ-001 | P1 | M1 | TODO | M | Model selection and placement with working-plane preview, confirm/cancel, numeric Move/Rotate/Scale, and Delete. One completed gesture produces one Undo command. | CORE-002, API-001 |

## Rendering and materials

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| VIEW-001 | P0 | M1 | IN_PROGRESS | L | Wireframe, Hidden Line, and white Shading with visible geometric edges. Use OCCT polygonal HLR for visible-edge classification and `lyon_tessellation` for uniform 2 px screen-space strokes. No CAD tessellation diagonals, half-covered edges, tapering, or hidden back edges at normal/close/oblique views. Wireframe shows all topological edges. Automated image tests and a manual Windows UI smoke must pass. | ENV-001 |
| VIEW-002 | P2 | M1 | TODO | M | Visual-style settings for per-style edge color/width, Outline color/width/enabled state, and Hidden Line/Shading surface color, with live preview, Reset Defaults, and persistence. Display settings never alter geometry or assigned materials. | VIEW-001, UI-002 |
| VIEW-003 | P1 | M1 | DONE | M | Flat Shading uses one normal per render triangle and visible topological edges; regular Shading uses smooth OCCT nodal surface normals. The cube preserves hard CAD-face boundaries in both modes, while a curved NURBS fixture visibly distinguishes smooth and flat shading. | VIEW-001 |
| VIEW-004 | P1 | M1 | TODO | M | Cache HLR by scene and camera revision and move expensive recomputation off the UI thread for larger models. Keep interactive orbit responsive; cancelled/stale jobs must not replace newer results. | VIEW-001, CORE-001 |
| VIEW-005 | P1 | M1 | TODO | S | Extend smooth/flat shading to imported meshes: regular Shading uses valid imported vertex normals or a documented generated fallback, while Flat Shading derives triangle normals without overwriting source mesh data. Add hard-edge and curved-mesh fixtures. | CORE-001, IO-001 |
| VIEW-006 | P1 | M1 | TODO | M | Optional object Outline/Profile lines emphasize only visible projected silhouettes and external object boundaries, not internal geometric edges. Use occlusion-correct screen-space strokes with consistent weight distinct from regular edges; never show rear outlines through an object. Verify cube, curved, close/oblique, and overlapping-object fixtures. | VIEW-001 |
| MAT-001 | P1 | M1 | TODO | M | Separate Materials style with basic opaque color and Default Object Color; missing material uses the default. Shading remains white. | VIEW-001 |
| MAT-002 | P3 | Future | DEFERRED | XL | UVs/textures, transparency, PBR, lighting, and shadows. Until implemented, report exchange losses explicitly. | MAT-001 |

## Tool API and tools

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| API-001 | P0 | M1 | DONE | M | Internal Rust tool registry, metadata, lifecycle, input, selection/snapping, preview, and document commands. An example tool registers without Toolbar-specific branches; UI and viewport input do not conflict. | CORE-001, CAM-001 |
| TOOL-001 | P0 | M1 | DONE | M | Tape Measure selects two vertices, highlights them, draws a segment, reports meters, and cancels with Esc. CAD uses topological vertices; meshes use source vertices, not tessellation samples. Verify transforms and occlusion. | API-001, VIEW-001 |
| TOOL-002 | P2 | M1 | TODO | M | Replace per-pointer full vertex/triangle scans with scene-revision-keyed spatial acceleration for snapping and occlusion. Preserve exact/source vertex identity, transformed coordinates, visibility behavior, and deterministic screen-distance/depth ordering; stale cache jobs must not replace newer scene data. Benchmark on the fixed release fixture before enabling large-model claims. | TOOL-001, CORE-001 |
| API-002 | P3 | Future | DEFERRED | L | External extensions with SDK versioning, isolation, permissions, and compatibility. Do not promise a stable Rust ABI in M1. | API-001 |

## Import and export

Tool delivery order: Tape Measure → Import → Export. Every adapter reports supported data and losses; format support does not imply full property preservation.

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| IO-001 | P1 | M1 | TODO | M | Adapter registry, diagnostics, unit/axis conversion, scene-independent import preparation, atomic application, loss report, and cancellation of long operations. | CORE-002, API-001, TOOL-001 |
| IO-002 | P1 | M1 | TODO | L | OBJ import/export for meshes, normals, and OBJ/MTL diffuse color; selectable units (meters default) and up axis (Z default). Test polygons and relative references; do not promise textures. | IO-001, MAT-001 |
| IO-003 | P1 | M1 | TODO | L | GLB 2.0 import/export for static meshes, hierarchy/transforms, normals, and base color; convert Y-up ↔ Z-up and use meters. Diagnose animation, skinning, compression, and unsupported required extensions. | IO-001, MAT-001 |
| IO-004 | P3 | M2 | DEFERRED | L | 3DM via openNURBS, staged through curves/surfaces/B-rep/meshes, units, instances, and colors; validate trimmed-surface conversion into OCCT. | IO-001; SDK evaluation |
| IO-005 | P3 | M2 | BLOCKED | L | SKP import/export after SDK access and license review; define supported versions and component/material preservation. Blocker: SDK not obtained and terms not verified. | IO-001; SketchUp SDK |
| IO-006 | P3 | M2 | DEFERRED | L | IFC geometry import via IfcOpenShell with units, placements, GUIDs, and basic properties; do not claim complete BIM round trips. | IO-001; SDK evaluation |
| IO-007 | P3 | Future | DEFERRED | XL | IFC export and BIM exchange after entity/class/relationship modeling; select a supported schema and validate with an external validator. | IO-006, FUT-003 |

## Interface

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| UI-001 | P1 | M1 | IN_PROGRESS | M | English top Menu with Logo, active project name, and File/Edit/Toolbars/Panels/Help menus. File contains New, Open, Save, Save As, Import, Export; Edit contains Undo, Redo, Copy, Cut, Paste, Paste in Place, Preferences; Toolbars contains Edit Toolbars; Panels contains Edit Panels. Route entries through shared commands and show unavailable commands disabled rather than pretending they work. Verify keyboard operation, focus, DPI, and the unsaved-project marker. | ENV-001 |
| UI-002 | P2 | M1 | TODO | S | Preferences for Default Object Color and Default Background Color with reset and persistence; apply immediately without overwriting assigned materials. | UI-001, MAT-001 |
| UI-003 | P1 | M1 | IN_PROGRESS | M | SketchUp-inspired bottom status bar with active tool, metadata-driven contextual hints/shortcuts, errors, a right-aligned Measurements field, and a reusable progress/cancel contract. Tape Measure publishes its current formatted distance. Measurements remains read-only until numeric tool input is specified; wire progress/cancel to real background Import/Export operations rather than simulating work. Text-field focus must not trigger tools. | UI-001, IO-001 |
| UI-004 | P1 | M1 | IN_PROGRESS | L | Multiple movable Toolbars with equal square tool buttons, scalable metadata-driven icons, English hover names/shortcuts, and a persisted global small/large size option. The immutable Main Toolbar shows every registered tool grouped by separators. Edit Toolbars follows the SketchUp Windows pattern: Toolbars/Options tabs, visibility list, New/Rename/Delete/Reset/Reset All, screen-tip and button-size options. Drag from Main copies a tool reference; drag within or between user Toolbars reorders/moves it; dropping outside a Toolbar removes it. Docked Toolbars use compact shared edge hosts without names, can float or dock inside any of the four window edges, become vertical on left/right, support multiple bars per edge and overflow, and persist layout. The Toolbars menu provides direct visibility toggles. Preserve active-tool state, temporary navigation, DPI sizing, and registry-driven contents. | API-001, UI-001, CAM-001 |
| UI-005 | P1 | M1 | IN_PROGRESS | L | Narrow application Panels with a registry, show/hide state, tabs, floating windows, and docking only at the left or right window edge. The implemented foundation uses pinned `egui_dock` 0.18.0 inside two Arc-owned side hosts, persisted/validated layout, Edit Panels visibility/side controls and Reset Layout, plus real Model and Entity Info starter panels. Multiple Panels may share either side as tabs or vertical splits; top/bottom/viewport-center application docking is rejected. Add direct drag transfer between the two hosts, recover renamed IDs through explicit migrations, and verify resize/DPI manually before DONE. Do not use the panel tree for Toolbars. | UI-001 |

## Future capabilities

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| FUT-001 | P3 | Future | DEFERRED | XL | Agree on sketch-based workflow, working planes, sketches, constraints, and NURBS operations. Select an existing constraint solver after defining user scenarios. | CORE-001, API-001 |
| FUT-002 | P3 | Future | DEFERRED | XL | Agree on geometric/analytical nodes: port types, dependency graph, errors, caching, and cancellation. Initial examples are area/volume, not certified engineering analysis. | CORE-001, CORE-002 |
| FUT-003 | P3 | Future | DEFERRED | XL | Define BIM entities, levels, classifications, properties, and user behavior before implementation. | CORE-001 |

## Documentation, quality, and delivery

| ID | Priority | Stage | Status | Size | Task and acceptance | Dependencies |
|---|---|---|---|---|---|---|
| DOC-001 | P1 | M1 | TODO | M | Turn specifications into verified RU/EN user guides, API documentation with a compilable example, and developer build instructions. | Relevant features |
| QA-001 | P0 | M1 | TODO | M | CPU tests for accuracy, transforms, Undo, and Save; format fixtures and UI smoke checks. Cover a 0.5 m edge, √0.75 m diagonal, scaled cube, and failed import without scene damage. | Alongside features |
| BUILD-001 | P1 | M1 | TODO | M | Windows CI for fmt/clippy/test/build, pinned toolchain/OCCT and Cargo.lock, and a clean build following documentation. | ENV-001 |
| REL-001 | P2 | M1 | TODO | M | Windows package, dependency/DLL license inventory, version, error log, clean-machine smoke test, and viewport benchmark on a fixed fixture with hardware documented. | QA-001, DOC-001, BUILD-001 |

## Verification log

Add entries only after actual verification. Automated checks complement, but do not replace, a recorded manual UI smoke.

- 2026-11-27 — PREP-001: Checked 11 Markdown files, local links, code fences, 33 unique task IDs, and the Apache-2.0 text. All 14 retained external links returned HTTP 200; removed an unavailable archived OCCT source.
- 2026-11-27 — PREP-002: Published the public Arc repository on `main`; anonymous GitHub access confirmed visibility, Apache-2.0, and matching initial commit. Verified account authorship uses a private noreply address.
- 2026-11-27 — ENV-001: Pinned Rust 1.100.0 MSVC, OCCT 7.9.3, egui 0.33.3, and wgpu 27.0.1/DirectX 12. Built the window and exact cube/rational NURBS fixtures. Tests, fmt, clippy `-D warnings`, build, and a Windows runtime smoke passed.
- 2026-11-27 — CAM-001: Tests verify cursor zoom, no pivot jump, and preservation of the active tool during temporary navigation.
- 2026-11-27 — CAM-002: Added Top/Front/Right/Iso views without changing projection mode and safe Fit All for empty/distant scenes; camera tests passed.
- 2026-11-28 — VIEW-001 regression history: Two custom GPU edge implementations passed limited offscreen checks but failed manual visual acceptance because of tapering and hidden-edge leakage. They are superseded and are not accepted evidence.
- 2026-11-28 — VIEW-001 current automated verification: Replaced custom visibility/depth heuristics with OCCT `HLRBRep_PolyAlgo` visible intervals and custom stroke geometry with `lyon_tessellation` 2 px screen-space strokes. The geometry test confirms only four cube edges are visible in a perspective front view. GPU readback confirms equal side weights and no hidden back lines at Fit All and close range. Manual Windows UI smoke remains required before `DONE`.
- 2026-11-28 — VIEW-001 front/back regression: Manual feedback confirmed the stroke appearance is correct but exposed a reversed OCCT projector direction: the four returned lines belonged to the back face. The projector normal was reversed toward the observer, and the regression test now verifies that all four front-view segments lie on the nearest cube face (`Y = -0.25 m`). A manual recheck of corrected visibility remains required.
- 2026-11-28 — CORE-001: Added the UI/GPU-independent `arc-document` crate and routed prototype exact geometry through it. Six document tests verify monotonic stable IDs, distinct exact/mesh sources, materials, f64 transforms, explicit meter/Z-up convention, separate geometry/display tolerances, invalid-input rejection, and repeat display-mesh derivation without replacing or mutating the exact OCCT shape. Workspace fmt, clippy `-D warnings`, tests, and build passed.
- 2026-11-28 — VIEW-003: OCCT now supplies nodal normals computed from each CAD face and surface; face-local triangulations retain cube hard boundaries. Flat Shading uses a separate buffer with one derived normal per triangle and shares the HLR/lyon visible-edge overlay. CPU tests verify axis-aligned cube normals and varying NURBS nodal normals; GPU readback verifies that smooth and flat NURBS renders differ by more than 100 pixels. Workspace fmt, clippy `-D warnings`, tests, and build passed.
- 2026-11-28 — CORE-002: Added reversible `DocumentCommand` and `CommandHistory` APIs plus built-in transform, group insert/import, and group delete commands. Five command tests verify Undo/Redo, stable IDs and exact-shape ownership across restoration, atomic failure, one-step group import/delete, redo invalidation after a new edit, and cancellation without document mutation. Workspace fmt, clippy `-D warnings`, tests, and build passed.
- 2026-11-28 — API-001: Added the UI/GPU-independent `arc-tools` crate with validated registry metadata/factories, active-tool lifecycle and temporary navigation suspension, explicit UI → navigation → tool → viewport input priority, selection and vertex-snap contracts, preview primitives, and a document-command queue. Six tests verify metadata-driven registration without Toolbar branches, duplicate rejection, lifecycle/cancellation, safe error cleanup, input routing, stale-selection pruning, and queued Undoable command execution. Workspace fmt, clippy `-D warnings`, tests, and build passed.
- 2026-11-28 — TOOL-001: Added metadata-registered Tape Measure, exact CAD/source-mesh vertex snapping, transform-aware f64 world distances, triangle-based occlusion rejection, Wireframe access to occluded candidates, reference revalidation, DPI-independent point/segment/label previews, Esc cancellation, and preservation across temporary middle-button navigation. Eight focused snapping/measurement tests cover a 0.5 m distance, zero and cube-diagonal formatting, transformed exact geometry, hidden back vertices and Wireframe inclusion, source mesh vertices, deletion/revalidation, cancellation, and no document mutation. Workspace fmt, clippy `-D warnings`, tests, build, and a real DirectX 12 runtime startup passed; automated window interaction was unavailable because the Windows Computer Use native pipe was not running.
- 2026-11-28 — UI-001 foundation: Added the separate `arc-ui` crate, English Logo/project title and File/Edit/Toolbars/Panels/Help menus, shared Menu/shortcut command IDs, explicit availability, Ctrl+N New, Navigation Help, About Arc, dynamic window title, and unsaved `*` state. Four UI tests verify title formatting, shortcut/text-focus routing, disabled-by-default commands, and headless egui layout at 1×/1.5×/2×. Workspace fmt, clippy `-D warnings`, tests, build, and a DirectX 12 runtime startup passed. UI-001 remains `IN_PROGRESS` pending a manual Windows interaction check; unimplemented command backends remain disabled.
- 2026-11-29 — UI-004 foundation: Added an immutable registry-driven Main Toolbar and a tested `ToolbarLayout` for multiple named user Toolbars. Edit Toolbars supports create/rename/delete/show/hide/reset and top/bottom/left/right/floating placement; typed egui drag payloads copy from Main, move/reorder within or between user Toolbars, and remove on outside drop. Buttons are fixed 34 logical-pixel squares with tooltips, side Toolbars become vertical, and overflow scrolls. Four model tests cover lifecycle, copy/move/reorder/remove, placement, and missing tool IDs. Persistence and direct docking are recorded below; manual interaction verification remains, so UI-004 stays `IN_PROGRESS`.
- 2026-11-29 — UI-004 persistence: Enabled eframe desktop persistence and stored `ToolbarLayout` under a versioned key. Restore repairs duplicate/zero IDs, duplicate/empty names, empty tool IDs, and non-finite floating positions; unreadable RON falls back to the default Tools bar, while unavailable registered tools are removed during rendering. Three focused tests cover model repair, storage round trip, and invalid-data fallback. Direct docking is recorded below; manual interaction verification remains, so UI-004 stays `IN_PROGRESS`.
- 2026-11-29 — UI-004 direct docking: Added a dotted drag handle to each user Toolbar. Releasing within 48 logical pixels of the window boundary chooses the nearest top/bottom/left/right dock; releasing elsewhere creates a clamped floating placement, which the persistence slice saves. A focused model test covers all four edges and a center drop. Workspace fmt, clippy `-D warnings`, 51 tests, and build passed. UI-004 stays `IN_PROGRESS` pending manual interaction verification.
- 2026-11-29 — UI-004 SketchUp reference rework: Replaced one full-edge egui panel per Toolbar with one compact shared host per occupied edge; docked bars now omit names, use a small gray move handle, and separate tool categories/bars visually. Added Toolbars/Options tabs, direct visibility checkboxes in the Toolbars menu, New/Rename/Delete/Reset/Reset All, persisted screen-tip visibility, and equal 28/34 logical-pixel button choices. The immutable registry-driven Main Toolbar and Arc's four-edge rule remain product requirements even where current SketchUp differs. Official SketchUp Help was used as the behavioral reference. Workspace fmt, clippy `-D warnings`, 52 tests, build, and a real DirectX 12 startup passed. UI-004 remains `IN_PROGRESS` pending manual interaction verification.
- 2026-11-29 — UI-003 foundation: Replaced the prototype diagnostics strip with a reusable SketchUp-inspired status bar. It shows the active registered tool, `ToolDescriptor` hint and Esc action, navigation hints when no tool is active, the current Tape Measure preview value in a right-aligned Measurements field, and application errors. `OperationProgress` and a cancel result are implemented and headlessly tested but are not shown until a real background operation exists. One UI test covers hints, measurement, errors, progress, and 1×/1.5×/2× scales. Workspace fmt, clippy `-D warnings`, 53 tests, build, and a real DirectX 12 startup passed. UI-003 remains `IN_PROGRESS` until numeric measurement input and real IO progress/cancellation are implemented.
- 2026-11-29 — UI-004 icon and command-bar pass: Integrated the ready-made `egui-phosphor` 0.11.0/Phosphor Regular icon set compatible with egui 0.33 and added one shared Arc theme/icon mapper. Registry metadata now drives scalable Toolbar glyphs with a generic fallback; Tape Measure no longer uses generated initials. Replaced the textual Orbit/Pan/Zoom/Fit All/Grid/Views prototype controls with consistent 32-logical-pixel icon commands, selected states, English tooltips, and grouped lens/projection/style controls. Microsoft Command Bar and official SketchUp guidance informed sizing and grouping. Workspace fmt, clippy `-D warnings`, 54 tests, and build passed. The executable started, but automated Windows visual inspection was unavailable because the Computer Use native pipe could not connect; UI-004 remains `IN_PROGRESS` pending manual interaction and DPI verification.
- 2026-11-29 — UI-005 side-panel foundation: Pinned the ready-made `egui_dock` 0.18.0 component compatible with egui 0.33 and constrained it to two Arc-owned resizable left/right hosts with top/bottom-only internal splits. Added registry items, tabs, close/hide, detachable floating windows, Edit Panels visibility/side controls, Reset Layout, versioned persistence, duplicate/missing-ID repair, and real Model/Entity Info starter content. Two focused tests cover layout constraints/repair and storage fallback. Workspace fmt, clippy `-D warnings`, 56 tests, build, and DirectX 12 runtime startup passed. UI-005 remains `IN_PROGRESS`: direct drag between separate side hosts, explicit renamed-ID migrations, and manual resize/DPI interaction verification remain.
