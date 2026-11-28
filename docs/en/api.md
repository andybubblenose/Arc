# Tool API — contract design

[Русский](../ru/api.md) · [Home](../../README.md)

**Status:** the tool registry and tool lifecycle are not implemented. The internal `DocumentCommand`/`CommandHistory` foundation and reversible transform, group insert/import, and group delete commands are implemented in `arc-document`; the Tape Measure example below remains pseudocode. In M1, tools compile with the application. Stable ABI, DLL loading, and external script execution are outside M1.

## Boundaries

| Contract | Responsibility |
|---|---|
| `ToolDescriptor` | Unique ID, English label, catalog category, icon, hint, shortcut, availability condition |
| `ToolRegistry` | Registration, duplicate ID detection, available-tool enumeration |
| `Tool` | Activation, input handling, temporary preview, cancellation, deactivation |
| `ToolContext` | Document reads, selection, snapping, camera, command dispatch; no direct mutable GPU/kernel access |
| `SnapService` | Vertex search accounting for viewport, DPI, visibility, geometry type, world transform |
| `DocumentCommand` / `CommandHistory` | Implemented atomic document modification and Undo/Redo; errors leave the document unchanged and a new edit clears Redo |
| `PreviewOverlay` | Temporary lines, markers and labels cleared on completion/cancellation |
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

During API-001, turn the remaining tool contracts into concrete Rust types, test registration, cancellation and input routing, and replace the pseudocode with a compilable example. Future nodes should submit the same document commands rather than simulate UI clicks.
