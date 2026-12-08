# Lab: Make an edit recoverable

## Distinguish preview from commitment

In a document reader, someone might preview a darker theme without intending to keep it. Show the preview immediately, make the saved state explicit, and give the user a way back. Here Save applies a real change, Discard removes only a pending preview, and Undo restores one previous saved theme. While there is a pending preview, Undo reports how to keep or discard it rather than wiping it out.

![Theme preview leaves the saved theme intact. Save commits, Discard restores the preview from the saved theme, and Undo restores the previous saved theme when the preview is clean.](../images/reversible-theme.svg)

## Run both implementations

- [Python model and test](../code/python/recovery.py)
- [Rust model and test](../code/rust/recovery.rs)

The checks start at Light, traverse the complete reachable state graph, and inspect all 162 transitions across 27 states. In particular, saving twice cannot erase the previous version, and previewing or discarding cannot change the saved theme. A blocked undo must keep the draft intact and cannot report success. This is a pure state model: it makes no claim about persistent storage, competing clients, or screen-reader announcements.

## What to test with a person

Ask someone to preview Paper, keep Dark, and return to their original theme. At each step, ask them to predict what will happen when they leave and return. If they choose the right control but misunderstand what was kept, improve the feedback before adding another dialog.

See [action and evaluation](02.md) and [recovering from errors](05.md).
