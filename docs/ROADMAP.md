# Roadmap

Where Folio goes after v0.6.0. The goals from `HANDOFF.md` still decide
trade-offs: speed first, then looks, then Markdown coverage. Smaller fixes to
existing features stay in `HANDOFF.md` ("Next steps").

## Releases

| Release | Contents |
|---|---|
| **0.5** (released) | Files sidebar and go to file (`Ctrl+P`); spell check |
| **0.6** (released) | Mermaid diagrams; find & replace |
| **0.6.1** (released) | Fix: Ctrl+click on a link in the block being edited opened the document's first link |
| **0.6.2** (released) | Fix: the same for links in the table cell being edited |
| **0.6.3** (released) | Text width setting: Narrow, Wide or Full (default) |
| **0.6.4** (released) | Recent files: header menu, go to file, empty windows |
| **0.6.5** | Speed: large code blocks laid out in chunks; benchmarks for typing in a code block and for resizing (see "Speed work") |
| **0.7** | Change tracking (see below); images visible while their block is edited; word count |
| **0.8** | Export to HTML and PDF, printing; rich copy and paste |
| Later, maybe | Focus and typewriter modes, wiki links with backlinks, custom themes, Mermaid drawn natively (see "Speed work") |

## Typora features Folio lacks

Ranked by how much they are missed in daily use.

1. **Export and print.** HTML comes from pulldown-cmark's HTML output plus
   the theme as CSS. PDF and printing go through `GtkPrintOperation`, which
   hands out a Cairo context per page, so the existing Cairo painter
   (`paint.rs`) can draw pages; the new work is splitting the layout into
   pages.
2. **Rich clipboard.** Paste HTML (from browsers, Google Docs) as Markdown;
   copy HTML alongside Markdown so formatting survives a paste into mail.
   Treat pasted HTML as hostile input: cap it (Rune caps rich clipboard
   payloads at 4 MB), convert it with a forward-only tokenizer whose time is
   linear in the input, and test huge and deeply nested input.

Done: the files sidebar, go to file and spell check (0.5); Mermaid diagrams
and find & replace (0.6).

Also missing: focus and typewriter modes, word count (planned for 0.7).

### Left out on purpose

TeX-quality math. Typora renders it with a JavaScript library; doing it
properly without a web view means writing a math layout engine, which costs
the speed and size Folio exists for. Math stays TeX converted to Unicode.

Mermaid was in this list until 0.6: pure-Rust renderers appeared. Compared
on seven diagram types (`mermaid-svg`, `mermaid-rs-renderer`, `merman`),
`mermaid-svg` won: under 0.1 ms per diagram, +1.3 MB, 9 crates, plain SVG
text the system loader draws. `merman` (+21 MB, 216 crates) lost the spaces
between words through librsvg, and `mermaid-rs-renderer` (+4.4 MB) routed
flowchart and state edges poorly.

## Speed work

Found by reading the research notes of [Rune](https://github.com/anomalyco/rune),
a Rust GPU UI framework (wgpu, Parley), in November 2026. Rune itself is no
fit: it would replace GTK, which gives Folio input methods, clipboard,
dialogs and accessibility, and it has no releases yet. Its notes on editing
and resizing long Markdown led to these:

1. **Large code blocks (0.6.5).** A code block is one Pango layout, and
   Pango's line breaking rescans the rest of the text for every line
   (stack samples show `g_utf8_strlen` under `pango_layout_get_pixel_size`),
   so its cost grows with the square of the block. Measured with
   `--render`: a 1,000-line block takes about 0.25 s to lay out, and since
   every keystroke inside it lays it out again, typing there costs about
   ¼ s a key; a 20,000-line block (1.3 MB) took 86 s to open. The bench
   file has only small blocks, so this never showed. Fix: lay out a code
   block in chunks of about 100 lines, one Pango layout per chunk, as
   separate parts of the block (tables already have a part per cell, so
   caret, selection and hit-testing carry over); a keystroke then re-lays
   out one chunk, and paint skips chunks off screen. Add typing in a
   1,000-line code block to `--bench`.
2. **Resizing (0.6.5, measure first).** Rune's worst case was a live
   resize: every frame shaped every paragraph again (16 ms at 50 KB). Its
   fix keeps the shaping and only breaks lines again at the new width.
   Folio re-lays out the blocks on screen on every width change and has
   never measured it; add a resize step to `--bench` and decide from that.
3. **Highlighting caps.** Rune colours at most 32 KB or 8,192 runs of a
   block and keeps its scanners linear, since input can be hostile. Check
   Folio's highlighter for anything worse than linear, and cap it.
4. **Mermaid drawn natively (later).** Rune draws diagrams as shapes and
   text in the app's font, crisp at any zoom; Folio rasterizes SVG at 2×.
   Drawing `mermaid-svg`'s output through the `Painter` would need an SVG
   subset interpreter; worth it only if the raster looks soft in practice.

Testing ideas from the same notes, cheap to add: metamorphic checks such
as "laid out at width A, then B, then A again equals a fresh layout at A"
and "a click on the drawn caret lands on that caret". `editor::fuzz`
(incremental re-parse against a fresh parse) is already of this kind.

Rune's notes also confirm choices Folio made: one layout per Markdown block
is their advice for long notes (their best is 2.6 ms a keystroke at 200 KB;
Folio measures 0.42 ms at 750 KB), and undo steps that store only the
changed range are their planned fix.

## Change tracking: the feature Typora doesn't have

Folio and Typora both reload a file when another program changes it, but
neither shows what changed. Reading a `HANDOFF.md` while an agent rewrites
it, or a README after `git pull`, means finding the edits yourself.

- When the file changes on disk, changed blocks get a margin mark and a short
  highlight.
- A key jumps to the next or previous change.
- Optionally, compare against git's `HEAD` instead of the last reload, to see
  what changed since the last commit, rendered rather than as a raw diff.

It fits the existing code: every block knows its source range, and live
reload already re-parses the file, so the new work is a diff over blocks on
reload. Measure its cost on the 750 KB sample with `--bench` before settling
the design.

## Undecided

- **Automatic update checks.** Considered after 0.4.0 and put aside: an
  in-app check plus update-and-restart needs a check on a timer, a restart
  helper (single instance hands files to the old process), and a change to
  the "no network requests" promise. `folio --update` covers it for now.
- **Wiki links with backlinks.** Possible now that the files sidebar
  exists, but moves Folio towards Obsidian.
