# Technology and navigation research

[Русский](../ru/research.md) · [Home](../../README.md)

Research dates: 2026-11-27 to 2026-11-29. This records direction selection; SDK versions, access terms, and licenses must be rechecked during integration.

## Windows navigation

MMB = middle mouse button, RMB = right mouse button. The table covers basic controls; settings, projection and application context can change behavior.

| Application | Orbit | Pan | Zoom and behavior |
|---|---|---|---|
| [SketchUp](https://help.sketchup.com/en/sketchup/viewing-model) | MMB, O | Shift during Orbit; MMB+LMB; H | Wheel toward pointer; Z drag from center; Shift+Z Extents; Shift+Zoom drag changes FOV; degree/mm entry |
| [Revit](https://help.autodesk.com/cloudhelp/2026/ENU/RevitLT-DocumentPresent/files/GUID-A3F4A7B5-225F-46D2-99D3-4C9771282DCA.htm) | Shift+MMB in 3D | MMB | Wheel toward pointer; orbit around selection, otherwise model geometry |
| [Blender](https://docs.blender.org/manual/en/5.0/editors/3dview/navigate/navigation.html) | MMB | Shift+MMB | Wheel/Ctrl+MMB; point of interest, turntable/trackball options; profiles require more than button remapping |
| [Rhino](https://docs.mcneel.com/rhino/6/usersguide/en-us/html/ch-04_navigatingviewports.htm) | RMB in perspective | Shift+RMB in perspective, RMB in parallel | Wheel or Ctrl+RMB; handle parallel-projection behavior separately |

The archived Rhino source may move; the current entry point is [Rhino 8 Pan](https://docs.mcneel.com/rhino/8/help/en-us/commands/pan.htm). Verify the current Windows version before implementing its profile. Arc starts with documented SketchUp-like behavior, without claiming full compatibility with every application.

## Geometry and UI

- [Open CASCADE](https://github.com/Open-Cascade-SAS/OCCT): B-rep, NURBS, tessellation and geometry algorithms. Arc selects it as the primary kernel behind a C++ boundary; a specific release must be validated.
- [Truck](https://github.com/ricosjp/truck): a Rust CAD kernel considered as an alternative. Our OCCT choice follows exact-CAD and future integration needs; it is an architectural decision, not a comparative benchmark result.
- [wgpu](https://github.com/gfx-rs/wgpu): a graphics API, not a CAD engine. [egui](https://github.com/emilk/egui): Rust UI; an existing specialized architectural Toolbar system is not assumed.

## Desktop interface composition

- Official [SketchUp Toolbar Management](https://help.sketchup.com/en/sketchup/toolbars) groups tools by workflow, exposes toolbar visibility and reset controls, and offers screen-tip and large/small icon options. Official [LayOut toolbar customization](https://help.sketchup.com/en/layout/customizing-toolbars-and-menus) documents the Windows-style Toolbars/Commands/Options flow, New/Rename/Delete/Reset actions, drag-based command placement, and a small gray move handle. Arc adopts those interaction cues, compact shared dock rows, and appearance options without copying SketchUp assets.
- Arc intentionally retains agreed differences: Main Toolbar remains an immutable registry catalog, custom tools can dock to all four sides, and dragging from Main copies rather than moves a tool reference. Current SketchUp documents ordinary bars at top/bottom and its Large Tool Set at one side; Arc's four-edge behavior is a product requirement, not a compatibility claim.
- Microsoft's official [Command Bar guidance](https://learn.microsoft.com/en-us/windows/apps/design/controls/command-bar) recommends a compact row of icon commands, separators for logical groups, stable placement for recurring actions, vector-scaled 20 px primary icons, and overflow on narrow windows. Arc applies the desktop-relevant parts: 18–22 logical-pixel glyphs inside equal 28/34 logical-pixel targets, consistent grouping and hover names. Arc retains scroll overflow because user-created CAD Toolbars must preserve their exact order.
- [`egui-phosphor`](https://github.com/amperl/egui-phosphor) is a ready-made icon-font adapter for egui. Version 0.11.0 matches egui 0.33, is MIT OR Apache-2.0, and bundles MIT-licensed Phosphor Icons. Arc uses its Regular variant through one shared icon mapper; tool descriptors retain stable semantic icon names and unknown extension tools receive a safe generic glyph.

- egui 0.33.3 already provides a [`MenuBar`](https://docs.rs/egui/0.33.3/egui/containers/menu/struct.MenuBar.html) intended for a top panel. Arc should use it for File/Edit/Toolbars/Panels/Help rather than add another menu framework.
- egui's official [drag-and-drop example](https://github.com/emilk/egui/blob/0.33.3/crates/egui_demo_lib/src/demo/drag_and_drop.rs) demonstrates drop zones, draggable sources, insertion previews, reordering, and transfer between lists. These primitives fit ordered user Toolbars, but Arc still owns the persistent `ToolbarLayout`, immutable Main Toolbar rule, outside-drop removal, four-edge docking, and fixed square sizing. No evaluated crate provides that complete behavior without replacing Arc's tool registry model.
- [`egui_dock`](https://github.com/anhosh/egui_dock) provides tab docking, splitting, resize, detachable windows, and serializable state. Its official [changelog](https://github.com/anhosh/egui_dock/blob/main/CHANGELOG.md#egui_dock-0180---20251031) confirms that version 0.18.0 targets egui 0.33, matching Arc. It is the preferred Panel prototype, not a Toolbar solution. `AllowedSplits` limits split direction but does not by itself express “only the outer left/right application edges,” so Arc needs two explicit side hosts plus layout validation and cross-host move tests before pinning the dependency.
- [`egui_tiles`](https://github.com/rerun-io/egui_tiles) is a flexible alternative hierarchical layout library; its [0.14 release](https://github.com/rerun-io/egui_crates/releases/tag/egui_tiles-v0.14.0) targets egui 0.33. It is not selected because Arc needs constrained side Panels rather than a general editor layout, and adding two docking frameworks would increase state and migration complexity.

Decision: use built-in egui Menu and drag-and-drop for Menu/Toolbars, and pinned `egui_dock` 0.18.0 only inside two Arc-owned Panel side hosts. The prototype passed model, persistence, and invalid-layout recovery tests. Each host permits tabs, floating windows, and top/bottom internal splits; application-level top/bottom/center docking is structurally unavailable. Application commands, tool metadata, Toolbar layout, Panel registration, and Panel layout remain separate models. Direct drag transfer between the two independent hosts still needs an Arc bridge; Edit Panels provides an explicit side selector meanwhile.

## Edge rendering decision

- [OCCT Hidden Line Removal](https://github.com/Open-Cascade-SAS/OCCT/blob/master/dox/user_guides/modeling_algos/modeling_algos.md#hidden-line-removal) provides exact and polygonal algorithms. Arc uses `HLRBRep_PolyAlgo` for interactive visible intervals; exact `HLRBRep_Algo` remains an option for later drawing/export quality.
- [`lyon_tessellation::StrokeTessellator`](https://docs.rs/lyon_tessellation/latest/lyon_tessellation/struct.StrokeTessellator.html) turns paths into triangle strips and exposes line width, caps, joins, and tolerance. Arc uses it after camera projection so weight is constant in screen pixels.
- The official legacy [wgpu MSAA line example](https://github.com/gfx-rs/wgpu-rs/blob/master/examples/msaa-line/main.rs) confirms `LineList` plus MSAA as a simple thin-line path. It does not provide portable adjustable line width, so Arc keeps native lines for the grid but not for geometric edges.

This combination replaces experimental depth bias and depth-texture sampling. The tradeoff is CPU HLR work on camera changes; caching and cancellable background computation are required before large-model claims.

## Formats

- [openNURBS](https://developer.rhino3d.com/guides/opennurbs/what-is-opennurbs/) reads/writes 3DM. Official limitations include missing intersections, meshing, booleans and other operations. It cannot replace OCCT.
- [SketchUp SDK](https://extensions.sketchup.com/sketchup-sdk): public download was unavailable at research time; access must be requested. The [C API](https://extensions.sketchup.com/developers/sketchup_c_api/sketchup/index.html) requires relevant DLLs on Windows. Published documentation does not imply SDK redistribution permission.
- [IfcOpenShell geometry processing](https://docs.ifcopenshell.org/ifcopenshell-python/geometry_processing.html): existing IFC geometry processing; BIM semantics and correct export require a separate Arc data model.
- [glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html): right-handed coordinates, Y-up, linear distances in meters. Arc must explicitly convert axes during GLB exchange.
- OBJ and GLB in M1 exchange polygonal data. Fixtures must verify capabilities, limitations and losses rather than relying on a file extension alone.

## Practical boundaries

Do not build a CAD kernel, merge exact geometry with render meshes, or promise full IFC round trips without a BIM model. Keep photorealism and an external plugin runtime outside M1. Begin with a verifiable loop: open a scene → place a model → measure → save → reopen. Preserve shared commands and geometry services for future sketches/nodes; choose their behavior and solver after agreeing on use cases.
