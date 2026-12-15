# Editing behavior

One project owns one timeline. A stroke, eraser drag, graph gesture, visibility toggle, new layer or move is one edit. Undo and redo must still target the edited layer after selecting a different one. Selection, camera, preview channel and brush settings are session controls. Layer numbers identify layers within the session and follow them through moves. The v1 project schema stays unchanged.

A new or opened project starts clean. Only a successful project save sets a new clean point. Undo or redo to that point clears the unsaved indicator. Branching from an earlier state invalidates redo. Replacing a dirty project and closing require confirmation, including dropped files. Cancel or failed operations preserve the current project.

After a completed edit, store a separate recovery copy locally. Replace that copy atomically. Never use the source file as a recovery target. Another running editor must keep its own copy. On restart, let the user restore an interrupted project as unsaved, defer, or discard. A successful save, undo to clean, or confirmed discard retires the current copy. History and separately loaded OBJ geometry are outside recovery.

## Local storage

Each session uses a private recovery file under `OxyPaint/recovery` inside the platform data directory. On Windows this is Local AppData, on macOS it is ~/Library/Application Support, and on Linux it is XDG_STATE_HOME, XDG_DATA_HOME or ~/.local/state in that order. Flatpak uses its sandbox paths. Each recovery snapshot is a regular v1 project subject to the 16 MiB project limit. OS locks prevent another running editor from claiming an active snapshot. Later leaves the copy for a future launch. Failed writes leave the previous completed snapshot available.

## Editing checks

Paint on a lower layer, move it up, select the other layer and undo. Confirm the order changes back and redo restores it. Change the graph, close the window and cancel. In a disposable project, interrupt the editor after a completed stroke and relaunch. Recover the copy and save it under a new name. Check that the next launch is clean.
