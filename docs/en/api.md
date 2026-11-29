# Tool API — contract design

[Русский](../ru/api.md) · [Home](../../README.md)

**Status:** the internal tool foundation and Tape Measure are implemented in `arc-tools`: validated registry metadata and factories, lifecycle control, input-priority routing, source-vertex snapping with occlusion checks, renderer-independent previews, and a queue for confirmed `DocumentCommand` edits. `arc-app` activates the registered tool, routes viewport input, and renders its preview overlay. Reversible command history is implemented in `arc-document`. Registry-driven customizable Toolbars are implemented as an internal UI API; stable ABI, DLL loading, and external script execution are outside M1.

## Boundaries

| Contract | Responsibility |
|---|---|
| `ToolDescriptor` | Implemented unique ID, English label, catalog category, icon, hint, shortcut, availability condition |
| `ToolRegistry` | Implemented stable registration order, duplicate ID detection, metadata enumeration, and factory lookup |
| `Tool` / `ToolController` | Implemented activation, input handling, temporary navigation suspension, cancellation, safe error cleanup, and deactivation |
| `ToolContext` | Implemented document/selection reads, snapping access, preview output, and command dispatch; pointer events carry viewport rays and no mutable GPU/kernel access is exposed |
| `SnapService` | Implemented contract and `DocumentVertexSnapService` for source-vertex search accounting for viewport, DPI, visibility, geometry type, and world transform |
| `DocumentCommand` / `CommandHistory` | Implemented atomic document modification and Undo/Redo; errors leave the document unchanged and a new edit clears Redo |
| `PreviewOverlay` | Implemented renderer-independent temporary lines, markers, and labels cleared on completion/cancellation |
| `PanelCatalogItem` / `PanelLayout` | Implemented internal Panel registration, constrained left/right placement, visibility, validated persistence, and rendering callbacks; not a stable extension ABI |
| `CameraAction` / `NavigationProfile` | Independent Orbit/Pan/Zoom/SetFocalLength actions and input bindings |
| `FormatAdapter` | Capabilities, import/export preparation, diagnostics, loss reporting |
| `GeometryBackend` | Exact shape creation/storage, topological vertices, tessellation, serialization through the OCCT adapter |

## Interaction flow

Window input → UI focus → navigation handler → active tool. UI controls consume their own input; text entry does not trigger tool shortcuts. A navigation gesture captures input until release, temporarily suspends the tool, then returns control. Losing window focus releases input capture; unfinished document operations are not committed.

A tool reads the document and creates a preview. Confirm submits one command or transaction; Cancel clears the preview without touching the document. Built-in commands retain removed/inserted source objects so Undo restores stable IDs and exact geometry without cloning a render mesh. The immutable Main Toolbar and user Toolbars are built from `ToolDescriptor` without individual tool logic. Import first produces a temporary adapter result, then places and applies its object batch as one command.

## Example: Tape Measure

```text
registry.register(
  descriptor(id="measure.tape", label="Tape Measure", group="Tools"),
  factory=TapeMeasure
)

TapeMeasure.state = AwaitFirst

on_pointer_move(position, context):
  candidate = context.snapping.vertex(position)
  preview.highlight(candidate)
  if state is AwaitSecond(first) and candidate exists:
    preview.segment(first.world_position, candidate.world_position)
    preview.label(distance_f64(first.world_position, candidate.world_position))

on_left_click(position, context):
  candidate = context.snapping.vertex(position)
  if candidate is absent: return
  if state is AwaitSecond(first):
    state = Result(first, candidate)
  else:
    state = AwaitSecond(candidate)

on_cancel_or_deactivate():
  preview.clear()
  state = AwaitFirst
```

Tape Measure does not modify the document or create Undo commands. If the document changes during measurement, vertex references are revalidated; deletion of a source object cancels the measurement with a clear message. Measurement points come from source geometry in world coordinates, not GPU depth.

## Errors and evolution

A tool error clears previews, returns the application to a safe inactive state, and displays a message. FFI errors become structured results; handle ownership remains within the adapter. Heavy operations use job IDs, progress and cancellation; stale results must not be applied to a changed document without revision validation.

API-001 and TOOL-001 are implemented and tested in [`arc-tools`](../../crates/arc-tools/src/lib.rs), [`snap.rs`](../../crates/arc-tools/src/snap.rs), and [`tape_measure.rs`](../../crates/arc-tools/src/tape_measure.rs). Tests cover metadata-driven registration, lifecycle, temporary navigation, cancellation, input priority, source vertex types, transforms, occlusion, reference revalidation, distance display, and non-mutating measurement. DOC-001 will still extract a smaller standalone example. Future nodes should submit the same document commands rather than simulate UI clicks.
