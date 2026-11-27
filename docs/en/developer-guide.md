# Developer guide

[Русский](../ru/developer-guide.md) · [Home](../../README.md) · [Instructions](../../AGENTS.md)

**Status:** specification and roadmap. There is no application source, Cargo workspace, CI, or executable test suite yet.

## Technology decisions

| Component | Choice | Benefits and costs |
|---|---|---|
| Application | Rust | Ownership control and modularity; CAD library integration needs FFI |
| Exact geometry | Open CASCADE, C++ adapter | Existing B-rep/NURBS, tessellation and operations; more complex builds, ownership and error handling |
| GPU | wgpu | Portable graphics API; CAD styles, picking and rendering cache remain application work |
| UI | egui with a native host | Suitable for Rust tool interfaces; Ribbon and docking need custom layout |
| 3DM | openNURBS, later | Geometry exchange without an installed Rhino dependency; not a complete modeling kernel |
| IFC | IfcOpenShell, later | Existing IFC reading and geometry processing; needs alignment with document geometry and BIM structure |

This is the selected baseline to validate in ENV-001, not a set of integrated dependencies. Truck was considered as a Rust CAD kernel; it is not selected as the primary kernel without verifying required operation coverage. See [research](research.md) for sources and limitations.

## Modules and data

```text
UI / Ribbon ──> ToolRegistry / active Tool ──> DocumentCommand
Input ────────> NavigationProfile ──────────> Camera
                         Document (IDs, geometry refs, transforms, materials)
                           │            │                │
                    GeometryBackend  FormatAdapter   Native project I/O
                           │
                      OCCT adapter
                           │ tessellation + topology mapping
                    Render cache ──> wgpu viewport + tool overlay
```

The document does not import UI/GPU types. B-rep/NURBS shapes and meshes retain source identity; geometry changes invalidate render caches. Snap vertices map to source geometry. Object IDs persist through transforms and saving; persistent edge/face references across topology changes need a separate future-node solution.

Calculations use meters, f64, and right-handed Z-up coordinates. GPU data can be camera-relative when needed without reducing document precision. Geometry-operation tolerance, tessellation quality, and dimension display rounding are separate parameters. Basic M1 measurement checks target an absolute tolerance of 1e-6 m; this is not a universal CAD-operation accuracy promise.

Focal length uses a horizontal 36 mm sensor: `horizontal_fov = 2 * atan(36 / (2 * focal_mm))`; vertical FOV follows from aspect ratio. Input must be finite and positive; the M1 working range is 5–1000 mm. Initial focal length is 35 mm. Clipping adapts to the scene; changing focal length does not move the camera.

## Initial implementation and builds

1. Check Windows x64, Rust stable MSVC, MSVC C++ Build Tools/Windows SDK, and CMake. A rustup installation outside PATH is not necessarily missing; inspect its toolchain first.
2. Create a Cargo workspace separating document, geometry adapter, viewport, and application. Pin the toolchain, Cargo.lock, OCCT release, and reproducible OCCT build procedure.
3. Use a narrow C ABI from C++: opaque handles, explicit destruction and checked errors; no C++ exceptions across the ABI. Validate geometry cleanup and invalid arguments.
4. Obtain an OCCT cube, vertices and tessellation; test a separate NURBS surface. Display an egui/wgpu window with the cube and camera. This resolves technical risk before expanding UI work.
5. Add build/run commands and environment variables here only after a successful clean build. Do not present placeholder commands as working instructions.

Ship the application with required redistributable DLLs; users should not need Rust or CAD SDK installations. Select and pin exact versions during ENV-001 rather than following latest automatically.

## Document and errors

The native project needs a schema version, manifest, source shapes/meshes, materials, transforms and camera. Reading validates versions and resource limits before replacing the open document. Write to a temporary sibling file and atomically replace the destination; failure preserves the original. Unsupported newer versions produce a clear error rather than a partial load.

Editing commands are transactional. Import validates first, then preview and confirmation create one command. Long jobs report progress and support cancellation; results are checked against the document revision. The UI receives structured errors without crashing.

OBJ/GLB exporters account for world transforms and explicitly convert axes/units. Report discarded properties. Do not present mesh export as NURBS or BIM preservation. Native Save/Open is separate from exchange.

## Verification and release

- CPU: 0.5 m cube edge, √0.75 m diagonal, zero measurement, rotation/translation/nonuniform scale, snapping and tolerances.
- Integration: import → placement → Undo/Redo, OBJ/GLB scale/axis/color round trips, invalid files without scene changes, Save/Open and save failures.
- UI: camera gestures, cancellation and focus loss, navigation between measurement clicks, styles, all four Ribbon positions, resize/DPI and persisted settings.
- After code exists: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; Windows CI receives the same dependencies as local builds.
- Release: fixed performance fixture with GPU/CPU details, clean-Windows smoke test, dependency/DLL notices and working guides in both languages.

Never invent test results. At the documentation stage, check links, task structure, language equivalence, and absence of false claims about implemented features.

## Git and licenses

The default branch is main. Commits use the user's verified identity and GitHub private email configured locally for this repository. Do not modify global Git settings. Public publication of Arc is authorized; do not overwrite an existing repository with the same name.

Original code is Apache-2.0. OCCT and other dependencies retain their own terms: Arc's permissive license does not change library licenses. Before distribution, record versions, licenses, notices and redistribution permissions. Do not include SKP SDK files in Git without reviewing terms. Keys, local settings and private models are excluded through .gitignore.
