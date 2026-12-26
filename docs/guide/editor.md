---
pageClass: guide-page
---

# The editor

Start with a project open. Follow one object from selection to inspection, then change
its source and verify that the new revision was applied. The following tasks use the
same panels you will use while building an animation.

## Select an object

Click an active object in Preview, or its entry in Scene Tree or Timeline. The other
selection views follow it and Inspector shows its properties grouped by component name. Pause at a time when the
object exists. An object outside its lifetime will not be available to select.

Try selecting the circle from [first steps](start.md), then seek beyond a scheduled
removal. Seek back to recover the object and its earlier appearance.

## Find the panel for a task

| Area | Use |
| --- | --- |
| Home | Create and open projects, find recent projects, and open settings. |
| Files | Browse, create, rename, duplicate, and open source and asset files. |
| Preview | View the scene, select objects, and navigate with the editor cameras. |
| Scene Tree | Inspect active objects and select them in the hierarchy. |
| Inspector | Read and preview properties for the selected object. |
| Timeline | View scenes, properties, events, playback, and audio clips. |
| Console | Read prints, errors, and reload timings. A red X marks the tab while an error is present. |
| Sound | Select clips, including overlapping clips, and adjust volume and pan. |

Scene Tree, Timeline, and Preview share object selection. Inspector reads that
selection. Audio selection is separate. Inactive objects do not appear in editor views.

Click empty space in Files to clear the file selection.
Move sidebar panels with their dock position selector. The tabs and selector stay
visible as you scroll the panel contents. Sidebar positions and sizes are saved
automatically. Preview remains above the shared Timeline and Console area.

## Navigate the preview

Use the centered **Preview**, **2D**, and **3D** controls above the viewport, or
press `F1`, `F2`, and `F3` to switch modes. Editor
cameras let you inspect a composition without changing the scene's animated camera.
Press `0` to switch the camera view and `R` to reset the navigation transform. In 3D,
use W/A/S/D to move, Shift to move faster, and the directional views listed in **Editor
settings → Shortcuts**. Press `F` for fullscreen and `M` to show or hide margins.

Open **P** next to **M** in the viewport toolbar to choose a composition guide. Press
`P` to show or hide it in Preview, fullscreen, and the 2D editor. In 3D the guide
appears in the canvas camera view. The spiral menu offers four rotations, mirroring,
and optional subdivisions. These guides are editor overlays.

The first button in each viewport toolbar controls its quality and offers
**1/8x**, **1/4x**, **1/2x**, **1x** (default), and **2x**. **Preview**,
**2D**, and **3D** each keep an independent quality, restored from the user cache
when you reopen the editor. Lower values reduce internal rendering detail and GPU work for complex
scenes; **2x** increases detail. In **2D** and **3D**, internal buffer sizes follow
the visible viewport. Selection, guides, and controls remain at normal display
resolution. The composition, project resolution, screenshots, and MP4 exports keep
their original resolution and quality.

Pan, zoom, resets, camera locking, and 3D view changes ease toward their destination
with frame-rate-independent smoothing.

The video camera belongs to the canvas. Change it in code to affect the result.
Selection and navigation overlays do not appear in the MP4.

## Inspect and try a value

Click a component heading to collapse or expand its properties. Groups start expanded.
The Inspector remembers their state by group name while the project is open, including
when you reload the scene.

Pause before changing properties. An Inspector edit applies only at the current time. It
does not change Lua or save to the project, and it disappears when playback resumes, the
timeline moves, or the scene reloads. This also applies to objects with explicit IDs. To
keep a value, update the constructor options or add an animation in code.
Vectors, quads, and rotations show a reset button beside each edited channel.
Click it to restore that channel alone. Quaternion values are normalized for
the scene after editing or resetting a channel.

**Shader Uniforms** shows the current values of active scalar and floating-point
vector uniforms, including those declared only in GLSL. You can preview edits
there as with other properties. Other active types appear as read-only entries.

## Timeline and events

Drag with the right mouse button to seek. In a zoomed timeline, hold the drag at
either edge to scroll toward the start or end. The arrow keys move between frames,
and Space toggles playback. Press `L` to loop playback in the editor.

Project scene order comes from the manifest. When you focus a scene, the timeline and
Preview show time from zero to that scene's duration. The audible range also follows
the focused scene without changing its clips.

Use `k.event("Reading")` to add a named pause that you can adjust on the timeline.
Resolve pending source edits before changing events. Event times are saved in the [scene
metadata](projects.md#reloads-and-revisions).

Call `k.marker("Reveal", k.color("orange"))` to put a marker on the ruler at the
current Lua scheduling time. Use `k.marker()` for an unlabeled accent-colored
marker or `k.marker(nil, k.color("#60A5FA"))` to set only the color. Hover to see
the name of a labeled marker. Click to pause playback and seek to the exact
marker time. Double-click to open the Lua call site in the configured external
editor. Saved Lua edits update markers as soon as the new scene revision is active.

A trajectory declared with `k.trajectory` appears as an accent-colored dot
between the ruler and the scene. Hover to see its ID. Nearby dots stack at
their own timestamps as you zoom. Click a dot to open the trajectory in the
2D viewport. Click it again or press Escape to close it.

- Hover over empty space to preview the next point and segment. Click to append the point.
  A square marks a start fixed by Lua.
- Hover over a segment, vertex, or handle to highlight it. Drag a segment to bend it,
  or double-click it to insert a vertex while preserving the shape.
- Select a vertex to show its handles. Drag a handle to adjust curvature, or Alt-drag for an independent tangent.
- Drag a round vertex to move it. Right-click it to delete it, or select it and press Delete
  with the pointer over the viewport.

The editor saves trajectory changes in scene metadata when you finish a gesture.

Property channels reflect animations prepared in Lua. For imported sounds, use the
**Audio** area to move, trim, split, or delete clips. See [audio editing](audio.md).

## Edit and diagnose a revision

Double-click a file in the **Files** tree, or select it and press Enter, to edit it
externally. The VS Code and VSCodium
profiles also pass the project folder, leaving window selection to the external editor.
**Editor settings → External editor** offers VS Code, VSCodium, and a custom
graphical editor. The executable may be a full path or a command on PATH; enter it
without surrounding quotes. Relative executable paths containing directories resolve
against the project. On Windows, choose the installed `Code.exe` or `VSCodium.exe`.
No terminal editor or Kinematic editor extension is required.

Project and file arguments are JSON arrays of separate arguments. For VS Code and
VSCodium, the defaults are:

```json
["{project}"]
["{project}", "--goto", "{file}:{line}:{column}"]
```

`{project}` and `{file}` become absolute paths; `{line}` and `{column}` start at 1.
For a custom editor, follow its command-line syntax. Spaces and shell characters in
paths stay inside their argument; commands run without a shell. **Test project** and
**Test file** require an open project; the latter opens a scene at line 7, column 3.
Check the external window to confirm navigation. Launch and exit failures appear in
Console or the settings test result. Opening an editor never waits for it on the UI
thread.

Install the LuaLS integration provided by your external editor. Kinematic generates
`kinematic/cache/luals/kinematic.lua` from the same metadata as the [API
reference](../api/index.md), plus `components.lua` for custom components and objects.
Opening the project refreshes these files and creates `.luarc.json` if neither
`.luarc.json`, `.luarc.jsonc`, nor `.vscode/settings.json` exists. Existing configuration
is preserved. If you already have LuaLS settings, merge the entries from
`kinematic/cache/luals/luarc.json` into them, preserving your own library paths and
other choices. In editor-specific settings, prefix keys with `Lua.`; `.luarc.json`
uses unprefixed keys. If you already use `runtime.plugin`, integrate both plugins
manually rather than replacing it. LuaLS may ask you to trust the generated plugin.
See [LuaLS configuration](https://luals.github.io/wiki/configuration/) and
[plugin settings](https://luals.github.io/wiki/settings/#runtimeplugin).

Completion, hover, definitions, and formatting belong to the external editor. Save
Lua files there to update Kinematic. The existing file watcher also handles atomic
replacement saves and changes to required modules.

For a concrete check, change a circle radius to a string. Read the diagnostic and
notice that the last valid scene stays visible. Restore a number and check that the
pending or failure status clears before exporting.

The Preview centers the current error and its traceback when available. Click a line with a source location to open it in the external editor.
Select a runtime diagnostic in Console to open its file, line, and column externally. Console keeps up to 500 lines
and suppresses consecutive identical prints. The status shows pending edits, replay, or
failure. A visible image may still belong to the previous revision.

In **Editor settings → Appearance**, **Corner size** rounds shared controls,
menu and list highlights, windows, dialogs, and Timeline events.
**Window spacing** adjusts the gaps between docked panels. Dividers darken
the background where there is enough contrast and lighten near-black
backgrounds. Floating windows use a thin border that matches their title bar.

The Home screen keeps its top bar and footer, with no separators against its content.
The project controls and list have equal margins on all four sides.

## Settings and shortcuts

**Project settings** controls the project. **Editor settings** controls appearance and
editing behavior and lists all shortcuts. Global preferences and recent projects are
stored in `.kinematic` in the user data directory. Fonts and the manifest are stored in
the project. Settings windows and dialogs can be moved; only the dock position popup stays fixed. Preview volume and external editor preferences are restored when you reopen the editor.

| Action | Shortcut |
| --- | --- |
| Save project | Ctrl+S. |
| Return to projects | Ctrl+Shift+Q. |
| Exit | Ctrl+Q. |
| Show or hide sidebars | Tab. |
| Play or pause | Space. |
| Previous or next frame | Left or right arrow. |
| Go to start or end | Shift+left or right arrow. |
| Split audio | Ctrl+B. |
| Delete selected clip | Delete or Backspace. |

Files, Scene Tree, and Inspector occupy eight fixed dock positions: two columns,
each with an upper and lower position, on either side of the editor. Use the **...**
button in a panel to choose its position. Panels in the same position share one title row. Click a title to switch panels;
the active title uses normal text, other titles are muted, and hovering uses the accent color.
Resize the sidebars and their occupied divisions by dragging the separators.
Positions and sidebar sizes are restored when you reopen the editor.

**Tab** or the sidebar button at the left of the Preview mode controls hides and
restores both sidebars. Empty positions take
no space. Preview always occupies the center, with Timeline and Console sharing the
bottom dock. Switch panels using the names below the content. Click the active name
to collapse the content and expand Preview; click either name to reopen it. Drag the
separator above the content to resize it. Repository and version information stay
at the right of this same row inside the active Timeline or Console panel. Panels cannot float or be closed.

Editor shortcuts do not capture keys typed into text fields. Find the full list and
navigation bindings under **Shortcuts**, generated from the active action map.
