# User guide — behavior specification

[Русский](../ru/user-guide.md) · [Home](../../README.md) · [Tasks](../../TASKS.md)

**Status:** an early M1 prototype is available. It implements an exact 0.5 m cube, a NURBS test surface, Wireframe, Hidden Line, Shading with edges, grid, Perspective/Orthographic, Orbit, Pan, Zoom, Fit All, and focal length. Ribbon, Tape Measure, model placement, settings, and file operations below still describe agreed future behavior.

## Running the prototype

After one-time setup, run `run-arc.cmd` from the project root. Requirements and setup commands are in the [developer guide](developer-guide.md). The top bar contains camera tools, a `Views` menu for Top/Front/Right/Iso, focal length, projection, grid, visual style, and a `Cube · 0.5 m` / `NURBS surface` selector.

## Getting started

A new project opens a perspective view of a white 0.5 × 0.5 × 0.5 m cube against a light-gray `#D9D9D9` background. The cube base lies on Z=0, centered at X=0, Y=0. The measurement unit is meters. Initial focal length is 35 mm with a virtual horizontal sensor width of 36 mm; the camera targets the cube center and frames the entire cube.

## Camera

The initial profile resembles SketchUp; complete behavioral parity is not promised.

| Action | Control |
|---|---|
| Orbit | Hold the middle mouse button and drag |
| Pan | Shift + middle button; alternatively middle + left |
| Zoom | Scroll wheel, toward the pointer |
| Fit All | Shift+Z |
| Activate Orbit / Pan / Zoom tool | O / H / Z, then left-drag |
| Change Focal Length | Camera's Focal Length field; Shift-drag while Zoom is active |
| Cancel current action | Esc |

Orbit preserves the Z vertical. At gesture start, the current prototype uses the point under the pointer, otherwise the current camera target. Once selection is implemented, its center will take priority. Zoom over empty space uses the plane through the camera target. Navigation will temporarily suspend Tape Measure, then resume it with its first point preserved.

Focal Length changes perspective without moving the camera; normal Zoom changes distance. The UI displays millimeters and horizontal Field of View. Focal length does not apply in Orthographic, where Zoom changes scale. Top, Front, Right, and Iso preserve the current Perspective/Orthographic mode. Fit All frames objects; in an empty scene it restores the initial perspective view without creating a cube.

## Visual styles and settings

| Style | Result |
|---|---|
| Wireframe | All geometric edges, including occluded edges |
| Hidden Line | Visible geometric edges with white, unshaded occluding surfaces |
| Shading | White surfaces with simple lighting and visible geometric edges; initial style |
| Flat Shading | Planned: visibly faceted render triangles with constant face normals and geometric edges |
| Materials | Planned: basic opaque object colors; textures and PBR later |

The style selector in the top bar switches immediately. Geometric edges use a uniform screen-space weight (currently 1.5 physical pixels), so perspective and surface rasterization do not make one side thinner. CAD-face tessellation diagonals are hidden: the renderer receives edge curves separately from OCCT topology. An imported triangle mesh will use its source edges when mesh import is implemented.

Style customization is planned separately: per-style edge color and width, surface color, live preview, reset, and persistence. These settings will affect display only, not geometry or assigned materials.

Settings includes `Default Object Color` and `Default Background Color`, persisted across launches. Default object color applies to objects without an assigned material in Materials mode; changing it does not overwrite materials. Shading surfaces remain white. Background changes apply immediately in every style. Reset Defaults restores white and `#D9D9D9`.

The planned Toolbar keeps registry-driven contents and four-side docking, while its interaction and compact icon grouping should feel close to SketchUp: clear active-tool state, separators, name/shortcut tooltips, configurable visibility, and temporary camera navigation that does not replace the active tool. Intentional differences from SketchUp will be documented. Drag its handle to dock at the top, bottom, left, or right **inside the application window**. It becomes vertical on the left and right; its position persists and commands that do not fit remain accessible through overflow.

## Tape Measure

1. Select `Tape Measure` in the Ribbon.
2. Hover over a visible vertex; highlighting indicates the snap target.
3. Click the first vertex, then the second. A segment and distance in meters appear.
4. The result remains until the next measurement or Esc; it is a temporary measurement, not a saved annotation.

Snapping uses CAD topological vertices and source mesh vertices, not intermediate render-tessellation points. The search radius is 10 logical pixels, accounting for DPI; choose the closest visible vertex in screen space, breaking ties by depth. Occluded vertices are also available in Wireframe. A click without a valid vertex does not confirm a point. Selecting the same vertex twice yields zero distance. Measurements account for Move/Rotate/Scale.

## Models and files

`Import` opens OBJ or GLB. Data is validated before changing the project. A placement preview appears on Z=0, preserving internal model offsets; left-click confirms the imported root object's origin position, and Esc cancels. Select, Move, Rotate, Scale, and Delete are available after import, including numeric input. Undo reverses the whole import.

OBJ requires an explicit unit and up-axis choice, initially meters and Z. GLB uses meters; its Y-up coordinates are converted to the application's Z-up. Messages list unsupported data; a malformed file does not leave partially imported objects.

`Export` offers a format and `Selection` or `All` scope; the default is the selection if present, otherwise the entire scene. CAD geometry is tessellated for OBJ/GLB using configurable accuracy. This does not preserve editable NURBS. Colors are supported within the stated minimum scope; textures and other unsupported properties are reported as losses. Overwriting an existing file requires confirmation.

3DM, SKP, and IFC are not available yet. Unimplemented adapters must not appear as working format choices. See [TASKS.md](../../TASKS.md).

`Save` / `Save As` stores a native project; `Open` restores it. OBJ/GLB exchange does not replace project saving. Closing a modified project offers Save / Discard / Cancel. `Undo` / `Redo` affects the document; camera navigation does not clutter the editing history.
