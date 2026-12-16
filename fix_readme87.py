#!/usr/bin/env python3
"""README: Blocks, Polar array, ตาราง DXF, คำสั่ง b/i, xp"""
import subprocess, sys, tempfile, os

PATCH = r'''diff --git a/README.md b/README.md
--- a/README.md
+++ b/README.md
@@ -16,7 +16,8 @@
 - Mirror the selected objects across a line, with a live preview and a flip animation; keeps the originals, `Shift` deletes them. With more than 3000 objects selected the preview and animation show only the bounding box
 - Rotate and Scale the selected objects about a base point, with a live preview, the angle or factor shown on screen, or typed in the command bar; `Shift` keeps the originals
 - Fillet and Chamfer two straight lines, with a preview that shows the corner collapsing as you hover over the second line
-- Explode polylines into separate lines (`xp`)
+- Explode polylines and blocks (`xp`)
+- Blocks: make a block from the selected objects (`b`), insert it as many times as you like with a scale and rotation (`i`); every insert shares one definition, and the file keeps real DXF blocks
 - Break (`br`) removes the part between two points of a line, arc, circle or polyline; Join (`j`) merges lines and open polylines that touch end to end; Stretch (`st`) moves the points inside a crossing window
 - Move (`M`) and Copy (`co`) with a base point, a typed distance or `dx,dy`; Copy repeats until `Esc`
 - Query: Distance (`di`), Area (`aa`) and List (`li`)
@@ -32,7 +33,7 @@
 - Copy, cut and paste between drawings
 - Autosave: unsaved drawings are backed up every 2 minutes and offered back after a crash
 - Print (`Ctrl+P`): A0 to A4 or Letter, landscape or portrait, the current view, everything or a window you drag, fit to page or a fixed scale (1:1 to 1:500); choose a printer or save a PDF (on Windows a page preview is shown first)
-- Rectangular array with preview
+- Array (rectangular or polar) with preview
 - Multi-select with window/crossing selection (AutoCAD-style); the box stays anchored to the drawing when you zoom or pan while dragging
 - Drag the selected objects to move them, with snap
 - Undo / Redo
@@ -67,7 +68,7 @@
 | Solid / Hatch | Yes (as filled areas) | SOLID or HATCH |
 | Line-pattern hatch (made in Drafting) | - | Saved as separate lines |
 | Text / MText | Yes (plain text only; formatting is dropped) | Saved as TEXT, or MTEXT when multi-line |
-| Block insert (INSERT) | Yes (exploded into plain objects) | Saved as plain objects |
+| Block / INSERT | Yes (kept as a block; an INSERT with different X/Y scale, an array of inserts (MINSERT) or a dimension block is exploded into plain objects) | BLOCK + INSERT |
 | Dimension (any type) | Yes (drawn from the stored geometry, as plain lines and text) | - |
 
 Other entity types (tables, leaders, images, ...) are skipped when opening a file.
@@ -159,7 +160,7 @@
 | `Ctrl` + `P` | Print |
 | `Ctrl` + `C` / `X` / `V` | Copy / Cut / Paste (`Ctrl` + `Shift` + `V` pastes in place) |
 
-Copy, Rotate, Scale, Mirror, Fillet, Chamfer, Break, Join, Stretch, Explode and the queries have no single-key shortcut; use the buttons or the command bar. In a layout the single-key tool shortcuts are off.
+Copy, Rotate, Scale, Mirror, Fillet, Chamfer, Break, Join, Stretch, Explode, Block, Insert and the queries have no single-key shortcut; use the buttons or the command bar. In a layout the single-key tool shortcuts are off.
 
 ## Command Bar
 
@@ -189,12 +190,14 @@
 | `li`, `list` | Details of the selected objects |
 | `f`, `fillet`, `f [radius]` | Fillet two lines |
 | `ch`, `chamfer`, `ch [dist]` | Chamfer two lines |
-| `xp`, `explode` | Explode the selected polylines into lines |
+| `xp`, `explode` | Explode the selected polylines into lines, or blocks into their objects |
+| `b`, `block` | Make a block from the selected objects |
+| `i`, `insert` | Insert a block |
 | `h`, `hatch` | Hatch tool |
 | `tx`, `text` | Text tool |
 | `del`, `delete`, `erase` | Delete the selected objects |
 | `la`, `layer`, `layers` | Show or hide the Layers panel |
-| `ar`, `array` | Rectangular array |
+| `ar`, `array` | Array (rectangular or polar) |
 | `ortho`, `or` | Toggle Ortho |
 | `cursorsize [1-100]` | Crosshair size in % of the view (100 = full screen) |
 | `fit` | Zoom to fit (ignores far-away strays) |
@@ -305,7 +308,19 @@
 
 ## Explode
 
-Select polylines and type `xp` (or `explode`). Each polyline becomes separate lines, on the same layer and with the same colour and line style; a closed polyline gets its closing line too. The new lines stay selected and the step can be undone.
+Select polylines or blocks and type `xp` (or `explode`). Each polyline becomes separate lines, on the same layer and with the same colour and line style; a closed polyline gets its closing line too. A block is exploded one level: nested blocks stay blocks. The new objects stay selected and the step can be undone.
+
+## Blocks
+
+A block is a group of objects with a name and a base point. Every insert of a block points at the same definition, so it can be inserted many times without copying the objects.
+
+**Make:** select objects, then `b` (or Blocks > Make block in the right dock). Type a name and click the base point. The selection is replaced by one block insert at that point. Names can't be empty, repeat an existing block, start with `*` or contain `< > / \ " : ; ? * | = ` ` .
+
+**Insert:** `i` (or Blocks > Insert block). Pick the block (a preview is shown), a scale and a rotation, then click to place it; the outline follows the pointer and object snap works. Keep clicking to place more, `Esc` finishes. Inserts go on the current layer.
+
+A block is one object: select, move, copy, rotate, scale, mirror, array and delete it as a whole, and snap to the points inside it. Offset, Trim, Extend, Fillet and Chamfer don't work on a block; `xp` explodes it one level first. Objects inside a block that sit on layer `0` or use ByLayer take the layer and colour of the insert.
+
+Blocks are saved in the DXF as BLOCK and INSERT and come back as blocks when the file is opened. Copy and paste between tabs carries the block along.
 
 ## Hatch
 
@@ -340,7 +355,7 @@
 - Rotate and Scale have no "reference" option, and the scale factor from a click depends on screen pixels, so type the factor when you need an exact value.
 - In a layout, Undo/Redo is not available and a layout cannot be renamed.
 - MText formatting (bold, italic, colors, mixed sizes) is dropped; only plain text is kept.
-- Block inserts are exploded when a file is opened, so they are saved as plain objects.
+- Blocks are limited to one file: there is no block library, no way to redefine a block, and no Wblock. Inserts with different X/Y scale and MINSERT arrays are exploded when a file is opened.
 - Dimensions from a file are plain lines and text, not editable dimensions.
 - Block attributes (ATTRIB) are not shown.
 - DWG files can be opened but not saved; use Save As to write a DXF.
'''

def run(args, **kw):
    return subprocess.run(args, capture_output=True, text=True, **kw)

if not os.path.isdir(".git") and run(["git", "rev-parse", "--git-dir"]).returncode != 0:
    sys.exit("ต้องรันใน repo (git) ที่ root")
with tempfile.NamedTemporaryFile("w", suffix=".patch", delete=False) as f:
    f.write(PATCH)
    path = f.name
try:
    if run(["git", "apply", "--check", "-R", path]).returncode == 0:
        sys.exit("already applied")
    chk = run(["git", "apply", "--check", path])
    if chk.returncode != 0:
        print("apply ไม่ได้ (ไฟล์ในเครื่องต่างจากที่ผมใช้ทำ patch):\n" + chk.stderr)
        print("ส่งข้อความด้านบนมาให้ผม จะทำ patch ให้ตรงกับไฟล์ของคุณ")
        sys.exit(1)
    r = run(["git", "apply", "--whitespace=nowarn", path])
    if r.returncode != 0:
        sys.exit(r.stderr)
    print("OK")
finally:
    os.unlink(path)
