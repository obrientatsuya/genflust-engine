---
version: 1
slug: "editor-gpui"
primary_target: "editor-gpui"
related_targets: []
---

# Surface brief - Genflust native interfaces

Scope: sprite editor, VFX editor, Live View window, shared GPUI design system
and headless HUD palette.
Mode: Operate.
Audience: game developer/artist and AI agent sharing one project.
Job: draw sprites, tune VFX against runtime-identical preview, watch/play the
running game while reading and editing what the agent changed.
Constraints: GPUI native windows on Windows/Linux; English ASCII UI copy;
same TOML/PNG contracts as CLI; deterministic observation; calm mode.

## Direction contract

THESIS: An animation studio's backlit light table framed by ink-blue equipment, ruled by a monospaced frame rail; it refuses the warm-cream editorial notebook and the dark neon game HUD.

OWN-WORLD: Ink-blue shell (#132A46 / #183252) with cel-paper work ground (#EDF2F5), white film cells, signal-orange active cells (#C84516), pegbar-gold shell highlights (#F5B942), cel-cyan markers (#66D9F2), Bahnschrift-style DIN caps plus system UI and Consolas-style mono; 1px cool hairlines, 4-6px corners, no gradients or serif.

STORY: The maker opens a tool and immediately sees the live game, sprite canvas or VFX preview as the dominant work object under an ink-blue programme bar, with an exposure-sheet rail showing exactly where they are in time and what the agent changed; every control names its action and persists to the same project files.

FIRST VIEWPORT: Ink-blue top bar with registration mark, GENFLUST, surface/project crumb and mono revision, LIVE/PAUSED stamp or primary Save, and transport/command buttons; three-column workbench below: ink-blue left rail, cel-paper center stage/canvas with exposure-sheet timeline or metric strip, white right inspector/agent feed; quiet footer with status and key hints.

FORM: Operate, code-led, grounded direction 7 (own list, top-ranked); seed: 8ebb7d6f8673bba0.

FINISH: "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance".
