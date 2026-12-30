---
version: 1
slug: "editor-gpui"
primary_target: "editor-gpui"
related_targets: []
---

# Surface brief - Genflust native interfaces

Scope: sprite editor, VFX editor, Scene editor, Live View window and the
shared GPUI design system.
Mode: Operate.
Audience: game developer/artist and AI agent sharing one project.
Job: draw sprites, tune VFX against a runtime-identical preview, edit scenes on
the same TOML as the CLI, watch/play the running game while reading what the
agent changed.
Constraints: GPUI native windows on Windows/Linux; English ASCII UI copy;
same TOML/PNG contracts as CLI; deterministic observation; calm mode;
achromatic interface (colour only in content).

## Direction contract

THESIS: A medieval scriptorium rebuilt as a monochrome terminal; it refuses the ink-blue Exposure Sheet light table and the dark neon game HUD. Black shell, vellum paper, ASCII ornament, medieval glyphs.

OWN-WORLD: Pure black shell (`#000000` / `#0D0D0D` / `#1F1F1F`), white vellum work ground (`#FFFFFF` / `#F2F2F2`), grey hairlines (`#BDBDBD` / `#2A2A2A`), inverted ink blocks for primary actions, white blocks on the black shell, monospace voice (Consolas/Menlo/DejaVu Sans Mono) with Bahnschrift caps, 7-bit ASCII rules (`- - -`, `===`), ASCII cartouche `+--[ GENFLUST ]--+`, empty-state ASCII art, RPG Awesome 0.0.2 glyphs (`[+] [x] [!] [i] [~] [*] [>] [||]`), 0px corners, 1px hairlines; no gradients, no shadows, no chromatic chrome.

STORY: The maker opens a tool and immediately sees the live game, sprite canvas, VFX preview or scene stage as the dominant coloured content under a black programme bar carrying the ASCII cartouche and glyph actions; every control is a standard tool control named by its action, every state carries a glyph, and nothing explanatory survives that an affordance can say faster.

FIRST VIEWPORT: Black programme bar (`+--[ GENFLUST ]--+` + rune glyph, surface crumb, project, `[>] LIVE` / `[||] PAUSED` stamp, glyph transport/command buttons, inverted white primary Save); three-column workbench below: black rail with `>` + icon + caps headers and `>` inverted selected rows, vellum centre stage/canvas with ASCII-ruled section headers and `+` stage crop marks, vellum right inspector/feed; quiet vellum footer with an ASCII lamp and bracketed keycap hints.

FORM: Operate, code-led, grounded direction 7 (own list, top-ranked); brief fixed by the owner (SCRIPTORIUM, black and white only, ASCII art, RPG Awesome, text-affordance rule).

FINISH: "unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance". Contract tests in `crates/editor-gpui/tests/ui_{tokens,ascii,icons,copy}.rs`; evidence in `evidence/frontend-ui-scriptorium.md`.
