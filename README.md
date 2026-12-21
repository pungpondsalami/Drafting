![Drafting](docs/Drafting-logo-text.png)

# Drafting

A simple 2D CAD application for Linux, built with GTK4 and libadwaita. A Windows developer preview is also available.

![Drafting Screenshot](docs/Drafting-preview.png)

## Features

- Draw lines, circles, 3-point arcs, polylines, rectangles, ellipses, regular polygons, smooth curves through points (spline), points and dimensions (polygon, point and spline are under the More shapes button in the left dock) (linear, radius, diameter, angular; see [Dimensions](#dimensions))
- Grips: drag the small squares on selected objects to change them directly (ends, centres, radius, dimension text)
- Dimension style: arrowhead (filled, open, tick, dot), arrow size, text height and the number above or in the line, one style for the whole drawing and saved in the DXF
- Object snap: endpoint, midpoint, center, quadrant, intersection, perpendicular, tangent and nearest, each toggleable from the snap settings dock
- Grid snapping with adaptive LOD grid (snaps to every minor grid step)
- Ortho mode (`F8` or the Ortho button): lock lines, polylines, dimensions, the mirror axis and the rotate angle to horizontal or vertical; object snap overrides it
- Offset (line, circle, arc, polyline) with preview; the result is made on the click and a short animation plays over it
- Mirror the selected objects across a line, with a live preview and a flip animation; keeps the originals, `Shift` deletes them. With more than 3000 objects selected the preview and animation show only the bounding box
- Rotate and Scale the selected objects about a base point, with a live preview, the angle or factor shown on screen, or typed in the command bar; `Shift` keeps the originals
- Fillet and Chamfer two straight lines, with a preview that shows the corner collapsing as you hover over the second line
- Explode polylines and blocks (`xp`)
- The "Selected objects" strip in the Layers panel changes the layer, colour (or ByLayer), line weight and linetype of the selection, and has a Match button
- Match Properties (`ma`): click an object, then click others to give them its layer, colour, line weight and linetype
- Blocks: make a block from the selected objects (`b`), insert it as many times as you like with a scale and rotation (`i`); every insert shares one definition, and the file keeps real DXF blocks
- Break (`br`) removes the part between two points of a line, arc, circle or polyline; Join (`j`) merges lines and open polylines that touch end to end; Stretch (`st`) moves the points inside a crossing window
- Move (`M`) and Copy (`co`) with a base point, a typed distance or `dx,dy`; Copy repeats until `Esc`
- Query: Distance (`di`), Area (`aa`) and List (`li`)
- Short notifications above the command bar for results and errors
- Trim and Extend (line, arc, circle, polyline) with live preview; hold `Shift` to swap between the two
- Hatch: click inside a closed area and the boundary is found for you (circles inside are left out); lines, cross or solid, with angle and spacing
- Text: click a point and type in a box (several lines, height, rotation); double-click a text or a hatch to edit it
- Delete the selected objects (`Delete` key or `del` command)
- Layers: show/hide, lock and pick the current layer from the Layers panel (right dock, or the `la` command); new objects go on the current layer and are drawn in the layer's color
- Multi-tab support, with an unsaved-changes prompt before closing
- Open, Save and Save As for DXF files (the file path is remembered per tab); large files open in the background
- Model / Layout switch (AutoCAD style): sheets with several viewports, each with its own scale (1:50, 1:100, ...), saved in the DXF and printed as one page
- Copy, cut and paste between drawings
- Autosave: unsaved drawings are backed up every 2 minutes and offered back after a crash
- Print (`Ctrl+P`): A0 to A4 or Letter, landscape or portrait, the current view, everything or a window you drag, fit to page or a fixed scale (1:1 to 1:500); choose a printer or save a PDF (on Windows a page preview is shown first)
- Array (rectangular or polar) with a live preview and an animation
- Multi-select with window/crossing selection (AutoCAD-style); the box stays anchored to the drawing when you zoom or pan while dragging
- Drag the selected objects to move them, with snap
- Undo / Redo
- Command bar interface
- AutoCAD-style crosshair: a short red cross (size set with `cursorsize`) with a pick box when selecting
- Auto-pan at window edges
- Pan with the middle mouse button, `Space` + drag, or a two-finger scroll on a touchpad; zoom with the wheel, `Ctrl` + scroll or a pinch
- Wide zoom range (units are mm); the zoom-in limit shrinks for very large drawings so Cairo stays accurate
- Zoom to fit ignores a few far-away stray objects so the real drawing fills the view; `ze` zooms to everything
- AutoCAD-style `Z` zoom prompt: `e` extents, `a` all, `w` window, `p` previous, or a factor such as `2x`
- Text and MText display (read, move, copy and save)
- Open DXF and DWG files (DWG is read-only; Save writes DXF)
- Block inserts and dimensions from other CAD programs
- Line weight and linetype, shown as stored in the file and editable per layer and per object

## DXF Support

DXF and DWG files are read, and DXF files are written, with [acadrust](https://crates.io/crates/acadrust) (newer DXF versions supported).

| Entity | Open | Save |
|---|---|---|
| Line | Yes | Yes |
| Circle | Yes | Yes |
| Arc | Yes | Yes |
| LWPolyline | Yes (segments with a bulge are converted to arcs) | Yes |
| Spline | Yes (a spline whose fit points reproduce its curve stays editable; any other spline is flattened to a polyline) | Saved as a real SPLINE (an open spline drawn in Drafting; a closed one is saved as a polyline) |
| Point | Yes (not on the `Defpoints` layer) | Yes |
| Ellipse | Yes (flattened to a polyline) | Saved as a polyline |
| Dimensions drawn in Drafting (linear, radius, diameter, angular) | - | Saved as plain lines, arcs, arrowheads and TEXT; the style (arrow, sizes, text position) is stored in the DIMSTYLE table and read back from files saved by Drafting |
| Layers | Yes (true color, on/off, lock, line weight, linetype) | Yes |
| Entity color | ACI and true color | Yes |
| Line weight / linetype | Yes (per layer and per object, ByLayer / ByBlock, LTSCALE) | Yes |
| Solid / Hatch | Yes (as filled areas) | SOLID or HATCH |
| Line-pattern hatch (made in Drafting) | - | Saved as separate lines |
| Text / MText | Yes (plain text only; formatting is dropped) | Saved as TEXT, or MTEXT when multi-line |
| Block / INSERT | Yes (kept as a block; an INSERT with different X/Y scale, an array of inserts (MINSERT) or a dimension block is exploded into plain objects) | BLOCK + INSERT |
| Dimension (any type) | Yes (drawn from the stored geometry, as plain lines and text) | - |

Other entity types (tables, leaders, images, ...) are skipped when opening a file.

## Installation

### Linux (Flatpak) — Recommended

```sh
flatpak install com.pungpondsalami.drafting
```

> Flatpak is the primary supported platform.

### Windows (MSIX) — Developer Preview

Windows builds are published as MSIX packages on the [Releases page](https://github.com/pungpondsalami/Drafting/releases).

Download these four files into the same folder (check them against `SHA256SUMS.txt` if you like):

```
drafting.msix
drafting-cert.cer
install.bat
install.ps1
```

Double-click `install.bat` (it asks for administrator rights). The script trusts the certificate and installs the package.

The certificate is the same for every build, so after the first install you can simply double-click a newer `drafting.msix` to update.

> **Browser or SmartScreen warning?** The package is signed with a self-signed certificate, so Chrome or Windows SmartScreen may warn about the download. That is expected for an unsigned-by-a-public-CA developer preview. Verify the SHA-256 in `SHA256SUMS.txt` and keep the file; please don't turn off browser protection globally.

If you prefer to do it manually, from an Administrator PowerShell:

```powershell
Import-Certificate -FilePath .\drafting-cert.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Add-AppxPackage .\drafting.msix
```

See the [installation guide](docs/Steps_for_installing_Drafting_on_the_Windows_developer_version.pdf) for more details.

## Building from Source

### Requirements

- Rust (stable)
- GTK4 ≥ 4.20
- libadwaita ≥ 1.6
- Meson + Ninja

### Build

```sh
meson setup build
ninja -C build
ninja -C build install
```

Or for development:

```sh
cargo build
cargo run
```

## Preferences

Open with **☰ → Preferences** or `Ctrl+,`. Settings are saved in `~/.config/drafting/settings.ini` (inside the Flatpak: `~/.var/app/com.pungpondsalami.drafting/config/drafting/settings.ini`).

- **Appearance**: theme (system / light / dark) and the blurred Layout backdrop on or off.
- **Autosave**: on/off and the interval (15 s to 5 min). Takes effect immediately.
- **Snap on startup**: whether snap is on, and which object snap modes are on, when Drafting starts.
- **Updates**: *Check now* asks GitHub Releases whether a newer version exists and links to the release page. *Check on startup* does the same silently, at most once a day (off by default). Drafting never downloads or installs anything itself; update through Software/Bazaar (Flatpak), snapd (Snap) or the installer (Windows).

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `Ctrl+,` | Preferences |
| `L` | Line tool |
| `C` | Circle tool |
| `A` | 3-point arc tool |
| `P` | Polyline tool |
| `D` | Dimension tool |
| `O` | Offset tool |
| `T` | Trim tool (`Shift`: extend) |
| `E` | Extend tool (`Shift`: trim) |
| `H` | Hatch tool |
| `X` | Text tool |
| `R` | Rectangle tool |
| `M` | Move the selected objects |
| `Delete` | Delete the selected objects |
| `S` | Select mode |
| `Z` | ZOOM prompt (`e`, `a`, `w`, `p` or a factor) |
| `Ctrl` + `F` | Zoom to fit (in a layout: fit the sheet) |
| `F8` | Toggle Ortho |
| `F9` | Toggle Snap |
| `Ctrl` + `A` | Select all visible, unlocked objects |
| `Ctrl` + `1` | Show or hide the Properties panel |
| `Ctrl` + `P` | Print |
| `Ctrl` + `C` / `X` / `V` | Copy / Cut / Paste (`Ctrl` + `Shift` + `V` pastes in place) |

Copy, Rotate, Scale, Mirror, Fillet, Chamfer, Break, Join, Stretch, Explode, Block, Insert and the queries have no single-key shortcut; use the buttons or the command bar. In a layout the single-key tool shortcuts are off.

## Command Bar

Type commands in the command bar at the bottom:

| Command | Action |
|---|---|
| `l`, `line` | Line tool |
| `c`, `circle` | Circle tool |
| `a`, `arc` | 3-point arc tool |
| `pl`, `pline`, `polyline` | Polyline tool |
| `of`, `offset`, `of [dist]` | Offset tool |
| `tr`, `trim` | Trim tool |
| `ex`, `extend` | Extend tool |
| `mi`, `mirror` | Mirror the selected objects (select first) |
| `ro`, `rotate` | Rotate the selected objects (select first) |
| `sc`, `scale` | Scale the selected objects (select first) |
| `rec`, `rect`, `rectangle` | Rectangle tool |
| `el`, `ellipse` | Ellipse tool |
| `po`, `point` | Place points: each click puts a cross (fixed size on screen); repeat until `Esc`. Point snap works like an endpoint |
| `spl`, `spline` | Smooth curve through the points you click, `Enter` to finish. An open spline is a real spline (see [Limitations](#limitations)); `spl c` makes a closed curve (click the first point again or press `Enter`), `spl o` goes back to open |
| `pol`, `polygon` | Regular polygon: click the centre, then a corner. `pol 8` sets 8 sides, `pol c` makes the second click the middle of a side instead, `pol i` goes back to corners |
| `m`, `move` | Move the selected objects with a base point (select first) |
| `co`, `cp` | Copy the selected objects with a base point (select first) |
| `br`, `break` | Break tool |
| `j`, `join` | Join the selected lines and open polylines that touch end to end |
| `st`, `stretch` | Stretch (window-select right to left first) |
| `dr`, `dimradius` | Radius dimension: click a circle or arc, then where the text goes |
| `dd`, `dimdiameter` | Diameter dimension (same clicks as radius) |
| `da`, `dimangular` | Angular dimension: click two lines, then the arc position (the side you click picks which of the four angles) |
| `dimstyle`, `dst` | Dimension style: arrowhead, sizes, text position |
| `di`, `dist`, `distance` | Distance between two points |
| `aa`, `area` | Area and perimeter of a circle, closed polyline or hatch |
| `li`, `list` | Details of the selected objects |
| `f`, `fillet`, `f [radius]` | Fillet two lines |
| `ch`, `chamfer`, `ch [dist]` | Chamfer two lines |
| `xp`, `explode` | Explode the selected polylines into lines, or blocks into their objects |
| `ma`, `match`, `matchprop` | Match Properties: copy layer, colour and line style from one object to others |
| `b`, `block` | Make a block from the selected objects |
| `i`, `insert` | Insert a block |
| `wb`, `wblock` | Save a block as its own DXF file |
| `if`, `insertfile` | Insert a DXF or DWG file as a block |
| `h`, `hatch` | Hatch tool |
| `tx`, `text` | Text tool |
| `del`, `delete`, `erase` | Delete the selected objects |
| `la`, `layer`, `layers` | Show or hide the Layers panel |
| `pr`, `props`, `properties` | Show or hide the Properties panel |
| `ar`, `array` | Array (rectangular or polar) |
| `ortho`, `or` | Toggle Ortho |
| `cursorsize [1-100]` | Crosshair size in % of the view (100 = full screen) |
| `fit` | Zoom to fit (ignores far-away strays) |
| `ze`, `extents` | Zoom to every object |
| `z`, `zoom` | ZOOM prompt: `e` extents, `a` all, `w` window, `p` previous, or a factor (`zoom 2x`) |
| `u`, `undo` | Undo |
| `r`, `redo` | Redo |
| `o`, `open` | Open a DXF or DWG file |
| `save` | Save |
| `saveas` | Save As |
| `print`, `plot` | Print |
| `layout`, `lay` | Switch between Model and the drawing's layouts |
| `copy`, `cut`, `paste` | Copy, cut and paste objects |

In a layout only the file and clipboard commands (`layout`, `print`, `save`, `saveas`, `open`, `copy`, `cut`, `paste`) are accepted.

## Model and Layout

The button beside Save shows or hides a strip at the bottom of the window: **Model** | your layouts | **+**. Click a name to switch; the strip appears by itself when a file has layouts. Right-click a layout's name to delete it. Switching to another file returns to Model.

While a layout is shown the drawing tools, Undo/Redo and the single-key shortcuts are off, so nothing can change the hidden model by accident.

## Layouts and viewports

A **Layout** is a sheet of paper that looks into your drawing through one or more **viewports**, each at its own scale. Layouts are saved in the DXF file (as real paper-space layouts with viewports) and are listed in the bottom strip.

- Click **+** in the strip (or type `layout` when the drawing has none) to make a new layout. **New Layout** and **Delete Layout** are also in the layout's toolbar. A new layout is A3 landscape; change it with the Paper and Orientation boxes.
- **New Viewport**, then drag a rectangle on the sheet. The viewport shows what the Model is showing right now, at the nearest standard scale that fits it. So the quick way to place an area is: zoom the Model to the part you want, switch to the layout, and drag the frame.
- Click a viewport to select it. Drag it to move it; drag its bottom-right square to resize it (the contents stay where they are on the sheet).
- **Scale** sets 1:1 up to 1:1000, or 10:1 to 2:1 for enlarged details. **From Drawing View** refills the selected viewport from the Model's current view.
- **Edit Inside** lets you drag inside a viewport to pan the drawing, and scroll to step the scale. With it off, scroll zooms the sheet and the middle button pans the sheet. **Fit** (or `Ctrl+F`) shows the whole sheet. On a touchpad the sheet works like the model view: two-finger scroll pans, `Ctrl` + scroll or a pinch zooms (and steps the viewport scale when the pointer is over the selected viewport).
- `Delete` removes the selected viewport, `Esc` cancels or deselects.
- **Print…** (or `Ctrl+P`) prints the sheet at its real size; the **Lines** box chooses layer colours or all black.
- `Ctrl+V` in a layout pastes what you copied from the drawing onto the sheet, centred at the pointer, at 1:1 (1 mm in the drawing = 1 mm on paper). Use it for title blocks, notes and frames. Click a pasted group to select it, drag to move it, drag the square at its bottom-right corner to scale it (or use **Scale Objects…** to type a factor), `Delete` removes it. `Ctrl+C` on a selected group or viewport copies it; pasting a viewport makes another one. Things on the sheet are saved in the DXF too, but come back as separate objects (not groups).

Viewports follow the drawing live, so edits show up right away. Only plan-view viewports are read from DXF files made elsewhere; other paper-space content (title blocks, text on the sheet) is not kept.

## Copy and paste

`Ctrl+C` copies the selected objects, `Ctrl+X` cuts them, and `Ctrl+V` pastes them with their centre at the mouse pointer. `Ctrl+Shift+V` pastes at the original position. The pasted objects stay selected, so you can move them straight away. Copying works between tabs; a layer the other drawing doesn't have is created. The commands are `copy`, `cut` and `paste`. The copy lives inside Drafting only (not the system clipboard).

## Autosave and recovery

Every 2 minutes (configurable, or off, in Preferences) Drafting writes a backup of each tab that has unsaved changes. Your real file is never touched by the backup; it is only replaced when you save. The backup is deleted when you save or discard the tab. If Drafting closed unexpectedly, the next start asks whether to recover the backed-up drawings; recovered tabs keep their name and file path and count as unsaved.

Backups are kept in `~/.local/share/drafting/autosave` (inside the Flatpak: `~/.var/app/com.pungpondsalami.drafting/data/drafting/autosave`). Objects of types Drafting can't open are not in the backup, the same as when saving.

## Print

`Ctrl+P` (or `print`) opens the print settings:

- **Paper**: A4, A3, A2, A1, A0 or Letter, landscape or portrait, with a 10 mm margin.
- **Area**: what you see now, everything, or a **Window**: after pressing Print… drag a rectangle on the drawing (object snap works; `Esc` cancels).
- **Scale**: fit to the page, or 1:1 up to 1:500 centred on the area (drawings are in mm).
- **Lines**: black, or the layer colours (white becomes black).

The next window picks the printer, or "Print to File" for a PDF. Line weights print at their real size (0.25 mm = 0.25 mm). Selection highlights are never printed. The Windows print window has no preview of its own, so Drafting shows a page preview first; press Print… there to continue.

## Move and Copy

Select objects, then press `M` (Move) or type `co` (Copy), or use the buttons in the right dock. With nothing selected the tool does not start and a hint is shown.

1. Click the **base point** (object snap works).
2. Click the **second point**, or type a distance and press Enter (the objects go that far toward the pointer), or type `dx,dy`. A preview follows the pointer.

Move finishes after one go. Copy keeps the originals and repeats from the same base point until you press `Esc`. Ortho locks the direction, and each step can be undone.

## Query

- **Distance** (`di`): click two points; the distance, ΔX, ΔY and angle are shown.
- **Area** (`aa`): click a circle, a closed polyline or a hatch (on its line or inside it; when shapes are nested the smallest one under the click is used) to get its area and perimeter. A hatch with islands subtracts the islands.
- **List** (`li`): the type, layer, position and size of the selected objects (the first 8).

The buttons are in the Query menu of the right dock. Results appear as a short notification above the command bar.

## Object snap

Endpoint, midpoint, center, quadrant and intersection snap as you hover. **Perpendicular** and **Tangent** use the previous point of the current command (for example the first point of a line) as their reference, so they only appear once a first point is picked. **Nearest** snaps to the closest point on any object and is off by default so it does not override the grid. Turn each one on or off from the snap settings dock.

## Trim and Extend

- **Trim**: click the part of an object to remove. Every other object acts as a cutting edge. A circle needs two cutting edges.
- **Extend**: click near the end of a line, arc or polyline to extend it to the nearest boundary.
- Objects that only touch at an endpoint do not count as crossing.

## Mirror

Select objects, then start Mirror (`mi` or the Mirror button). Click two points for the mirror line. The originals are kept; hold `Shift` on the second click to delete them. Text is moved to its mirrored position but its letters are not flipped (like AutoCAD with `MIRRTEXT` = 0). Ortho and object snap work for the axis points.

## Rotate and Scale

Select objects, then start Rotate (`ro`) or Scale (`sc`), or press their buttons in the right dock. With nothing selected the tool does not start and a hint is shown.

1. Click the **base point** (object snap works).
2. **Rotate**: move the mouse; the angle (direction from the base point to the pointer, 0° = right, counter-clockwise) is shown at the top and a preview follows. Click to confirm, or type degrees in the command bar and press Enter. Ortho locks the angle to 0/90/180/270°.
3. **Scale**: the factor is the pointer's distance from the base point in screen pixels divided by 100 (100 px = ×1). Click to confirm, or type a factor (for example `2` or `0.5`) and press Enter.

Hold `Shift` while confirming to keep the originals and make a rotated or scaled copy. Text height, circle and arc radius, dimension offsets and hatch spacing scale with the objects; hatch angles rotate with them. With more than 3000 objects selected the preview shows only the bounding box. The change is applied at once and the animation is only played over it.

## Fillet and Chamfer

Start Fillet (`f`, or `f 5` to set the radius) or Chamfer (`ch`, or `ch 5` to set the distance), click the first line, then the second. While the pointer is over the second line a preview shows the corner collapsing into the result; move away and it relaxes back.

- The part of each line you clicked is the part that is kept; the rest beyond the corner is cut away. Lines that do not reach each other are extended to meet.
- A fillet of radius 0 simply joins the two lines at their corner. In Fillet or Chamfer mode you can type a new number in the command bar at any time.
- Only straight lines are supported. For polylines (for example a rectangle from a DXF file) select them and run `xp` first.
- "Lines are too short for this size" means the radius or distance is larger than what the lines allow; "Lines are parallel" means they never meet.

## Explode

Select polylines, splines or blocks and type `xp` (or `explode`). A spline becomes one polyline (explode again for lines). Each polyline becomes separate lines, on the same layer and with the same colour and line style; a closed polyline gets its closing line too. A block is exploded one level: nested blocks stay blocks. The new objects stay selected and the step can be undone.

## Dimensions

The Dimension button in the left dock opens a menu with four kinds (`D` keeps picking a linear dimension):

- **Linear** (`D`): click the two points, then click where the dimension line goes. The line is parallel to the two points.
- **Radius** (`dr`): click a circle or an arc, then where the text goes. Shows `R` and the radius.
- **Diameter** (`dd`): the same clicks. Shows `Ø` and the diameter.
- **Angular** (`da`): click two lines, then where the arc goes. The side of each line you click and the arc position decide which of the four angles is measured, so reflex angles work too.

Radius, diameter and angular keep going until `Esc`. A dimension is one object: it can be selected, moved, copied, rotated, scaled, mirrored and deleted, and the number is always recalculated from the geometry. Trim, Offset and Extend don't work on dimensions.

**Style** (Dimension menu > Style…, or `dimstyle`) is shared by every dimension in the drawing, so a change applies to all of them and can be undone:

- Arrowhead: filled arrow, open arrow, tick (slash) or dot.
- Arrow size and text height, in drawing units, so they grow and shrink with zoom like the rest of the drawing.
- Text position: above the dimension line, or in the line (the line is cut to make room when it is long enough). The number is turned along the line and always reads from the bottom or the right.

The style is saved in the DXF (DIMSTYLE table) and read back from files saved by Drafting. Files from other programs keep Drafting's default style, because their values are often in other units.

## Grips

Select objects and small squares appear on them. Click one and drag; it follows the snap points, and `Esc` while dragging puts the object back. Releasing the mouse ends the edit, and Undo takes it back in one step.

| Object | Grips |
|--------|-------|
| Line | both ends (stretch), middle (move) |
| Circle | centre (move), four points on the circle (change the radius) |
| Arc | centre (move), both ends (change the angle), middle (change the radius) |
| Polyline | every vertex |
| Text, block, point | the insertion point |
| Linear dimension | both points, and the middle of the dimension line (the distance from the object) |
| Radius, diameter, angular dimension | every point; the text point moves the number and the arrow without changing the measured value |

Grips are not shown for hatches and fills, for objects on hidden or locked layers, or when more than 100 objects are selected.

## Match Properties

Type `ma` (or press Match in the Selected objects row of the Layers panel), click the object to copy from, then click the objects to change. It copies the layer, colour, line weight and linetype, works on blocks too, and keeps going until `Esc`. Each change can be undone.

## Right-click menu

Right-click the canvas. In Select mode, on an object (it gets selected if it wasn't) the menu has Move, Copy, Rotate, Scale, Mirror, Properties, Match properties, Explode (for polylines, splines and blocks), Make block, Cut, Copy to clipboard and Delete. On empty space it has Paste, Select all, Undo, Redo, Zoom to fit and Properties. The first item in both is Repeat followed by the last tool you used. While a tool is active, right-click works like `Enter` in AutoCAD: it finishes the polyline or spline you are drawing, and otherwise ends the tool (the selection is kept, unlike `Esc`). The items run the same commands as the command bar. The menu is off in a layout.

## Properties

Select one object and open the Properties panel (the button under Layers in the right dock, `Ctrl` + `1`, or `pr`). It lists the object's own values and you edit them by typing a number and pressing `Enter` (or `Tab`): the start and end points, length and angle of a line, the centre and radius or diameter of a circle, the angles of an arc, the position, height, rotation and content of a text (write `\n` for a new line), the position, scale, rotation and mirror of a block, whether a polyline is closed, and the offset of a dimension. Length, area and similar values are shown read-only. The panel follows the object while you drag it or its grips. Layer, colour, line weight and linetype are in the Selected objects row of the Layers panel. With several objects selected the panel only shows how many. Each edit is one Undo step, and objects on a locked layer can't be edited. `Esc` in a field drops what you typed and returns to the canvas without deselecting.

The Properties and Layers panels share the same spot, so opening one closes the other.

## Blocks

A block is a group of objects with a name and a base point. Every insert of a block points at the same definition, so it can be inserted many times without copying the objects.

**Make:** select objects, then `b` (or the Blocks button in the right dock > Make block). Type a name and click the base point. The selection is replaced by one block insert at that point. Names can't be empty, start with `*` or contain `< > / \ " : ; ? * | = ` ` .

**Redefine:** make a block with a name that already exists and Drafting asks whether to redefine it. If you agree, the selected objects become the new definition and every insert of that block changes with it, including blocks that contain it. A block can't contain itself. Undo brings the old definition back.

**Save as file (Wblock):** `wb` (or the Blocks button > Save block as file…). Pick a block and a file name. The file holds only that block's objects, with the base point moved to 0,0, so it opens as a normal drawing in any DXF program.

**Insert file as block:** `if` (or the Blocks button > Insert file as block…). Pick a DXF or DWG file; everything in it becomes a block named after the file (`name_2` if that name is taken), with 0,0 as its base point, and the Insert box opens so you can place it. Only the objects count: layouts and viewports in the file are ignored. This is how you build your own symbol library: keep one file per symbol.

**Insert:** `i` (or the Blocks button > Insert block). Pick the block (a preview is shown), a scale and a rotation, then click to place it; the outline follows the pointer and object snap works. Keep clicking to place more, `Esc` finishes. Inserts go on the current layer.

A block is one object: select, move, copy, rotate, scale, mirror, array and delete it as a whole, and snap to the points inside it. Offset, Trim, Extend, Fillet and Chamfer don't work on a block; `xp` explodes it one level first. Objects inside a block that sit on layer `0` or use ByLayer take the layer and colour of the insert.

Blocks are saved in the DXF as BLOCK and INSERT and come back as blocks when the file is opened. Copy and paste between tabs carries the block along.

## Array

Type `ar` (or press the Array button) with objects selected. The panel switches between **Rectangular** (rows, columns and the spacing in X and Y), **Polar** (number of items, angle to fill, and whether the items rotate) and **Path** (see below). For Polar, click the centre point. The result is previewed as you change the numbers, and a short animation plays when the array is made.

**Path:** click a line, arc, circle or polyline to use as the path (it turns blue). The selected objects are treated as sitting at the start of the path, and the copies are placed along it, keeping their offset from that start point.
- **Items** is the total number including the original.
- **Divide evenly** spreads the items over the whole path (the last one lands on the end of an open path; on a closed path nothing repeats the start). Turn it off to set the **Distance** between items; copies that would fall beyond the end are dropped.
- **Align to path** turns each copy to follow the direction of the path, so items follow curves and corners.
- The path itself is not copied if it is part of the selection.

## Hatch

Pick Hatch (`H`, `hatch` or the button in the right dock), choose Lines, Cross or Solid with the angle and spacing in the panel, then click inside a closed area. Drafting finds the boundary from the lines, circles, arcs and polylines around the click (hidden layers are ignored) and fills it. Stay in the tool to hatch more areas; `Esc` leaves it.

- Circles and closed polylines inside the area are left unhatched as islands. Islands made of separate lines are only found when they lie to the right of the click on the same row.
- A hatch is its own object: if you move or trim the boundary afterwards, the hatch stays where it was.
- Double-click a hatch (in Select mode) to change its pattern, angle or spacing. Mirror and Rotate turn the pattern angle too.
- Lines closer than 3 px on screen are drawn as a solid area.
- DXF: a hatch is saved as separate lines, so after reopening the file it is just lines. A hatch that comes from a DXF file is still opened as a plain outline or solid area.

## Text

Pick Text (`X`, `tx` or the button in the right dock), click where the text goes and type in the box: several lines, height and rotation in degrees. Single-line text sits on its baseline at the click, multi-line text hangs from its top-left corner. The height starts at about 16 px on screen and then remembers the last one you used. Double-click a text (in Select mode) to edit it.

## Layers

Open the panel with the layers button in the right dock (or type `la`).

- **Eye**: show or hide a layer. Hidden layers can't be picked or selected, and they are ignored by object snap and by Trim/Extend.
- **Lock**: locked layers stay visible and snappable (and still act as cutting edges), but their objects can't be selected or edited. The lock state is saved to DXF.
- **Click a name** to make it the current layer. New objects are created on it.
- Layers, their colors and per-object colors are read from DXF files and written back when you save.
- Right-click a layer name to rename or delete it (its objects move to layer 0). Layer add/rename/colour/delete can be undone with Ctrl+Z.
- Under the list, pick the line weight and linetype of the current layer.
- The **Selected objects** row sets, for the selected objects: the layer, the colour (the colour button, or `ByLayer` to follow the layer), the line weight and the linetype. A drop-down left blank means the selection mixes several values. The **Match** button starts Match Properties.
- Line weight is drawn as a fixed number of pixels (0.25 mm = 2 px) and does not grow with zoom. Patterns that get too fine to see are drawn solid.

## Limitations

- Fillet and Chamfer work on two straight lines only (use `xp` to break a polyline into lines first); arcs and circles are not supported.
- Rotate and Scale have no "reference" option, and the scale factor from a click depends on screen pixels, so type the factor when you need an exact value.
- In a layout, Undo/Redo is not available and a layout cannot be renamed.
- MText formatting (bold, italic, colors, mixed sizes) is dropped; only plain text is kept.
- Blocks are limited to one file: there is no built-in symbol library (use files with Insert file as block). Inserts with different X/Y scale and MINSERT arrays are exploded when a file is opened.
- Dimensions from a file are plain lines and text, not editable dimensions.
- The dimension style is one for the whole drawing; a single dimension can't have its own.
- An open spline is a real spline: it keeps its fit points (drag them with the grips, up to 200 per spline), moves, rotates, scales and mirrors as one object, and is saved as a DXF SPLINE. Offset, Trim, Extend, Break and Join don't work on it: use `xp` to turn it into a polyline first. A closed spline (`spl c`) is still a polyline of many short segments, and a spline with more than 200 fit points is kept as a polyline.
- A SPLINE from a file stays editable only when it is an open cubic spline with fit points whose curve matches the fit points; otherwise it is read as a polyline that follows the curve in the file.
- Block attributes (ATTRIB) are not shown.
- DWG files can be opened but not saved; use Save As to write a DXF.
- Linetypes that contain text or shapes are drawn as plain dashes.
- Undo keeps at most 100 steps and about one million objects in total, so very large drawings can be undone fewer times.
- Autosave backs up on a timer (2 minutes), so up to 2 minutes of work can still be lost; saving is still the safe way.

## License

GPL-3.0-or-later © 2026 Supakit Suptorranee
