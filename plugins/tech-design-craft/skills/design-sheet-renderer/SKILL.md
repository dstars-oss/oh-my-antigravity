---
name: design-sheet-renderer
description: >-
  Generate and visually verify executive-grade, multi-sheet rich-text Excel (.xlsx)
  technical requirement workbooks using zero-dependency Python stdlib OOXML. Use when
  rendering Sheet 1/2/3 design tables produced by tech-req-design, or when upgrading a
  plain technical spreadsheet with stage color bands, zebra striping, inline semantic
  rich-text highlighting, monospace command lines, and accurate merged-cell row heights.
---

# Design Sheet Renderer: Zero-Dependency Rich-Text Excel Delivery

Dense 6-to-11-column design matrices become unreadable as unformatted text walls. This skill pairs with `tech-req-design` to produce polished, self-contained `.xlsx` workbooks with **zero external Python dependencies** (`openpyxl` / `xlsxwriter` not required).

Reuse [xlsx_rich_builder.py](./scripts/xlsx_rich_builder.py) in every workbook generation script instead of hand-coding raw OOXML or per-phrase regexes from scratch.

## Visual Hierarchy & Built-in Formatters

Apply consistent, restrained visual cues using the built-in style constants and wording-agnostic formatters in `xlsx_rich_builder.py`:

1. **Table & Stage Palette**
   - Standard headers: `STYLE_HEADER` (Navy); Evidence column: `STYLE_HEADER_WARM` + `STYLE_EVIDENCE_ODD/EVEN` (Warm Brown / Ivory); Architecture & Logical Unit columns: `STYLE_HEADER_TEAL` + `STYLE_MINT_ODD/EVEN` (Teal / Mint).
   - `Sheet 2` Levels 1–2 lifecycle bands: index directly into `STAGE_STYLES[0..3]` → `(l1_style, l2_style, title_color)` covering Sky Blue, Amber, Rose, and Lavender.
2. **Inline Rich-Text Formatters (Semantic, Not Phrase-Locked)**
   - **Stage titles (`L1`/`L2`)**: `format_stage_cell(text, title_color, is_l1)` — bold stage title + muted `意图：` subtitle.
   - **Level 3 action & invariance (`Col D`)**: `format_l3_cell(text)` — bold action title + red badge for invariants (`强必经`/`必经`/`硬路径`) or amber for frequent actions (`高发`/`常见`).
   - **Evidence & commands (`Col E`)**: `format_evidence_cell(text)` — Indigo bold for any `【...】` source tag, `Consolas` monospace for command/code lines and inline `` `...` ``, muted gray for `无`.
   - **Difficulty & plain-language idea (`Col F`)**: `format_difficulty_idea_cell(text)` — matches any `【...难度：...】` lead (red for `高`/`极高`/`不可解`, amber for `中高`/`分层`, green otherwise) and softens trailing parenthetical reuse notes in gray.
   - **Numbered items (`Cols G, H, J` & `Sheet 3 Col D`)**: `format_numbered_cell(text)` — bolds short `1. 标题：` leads and inline difficulty callouts.
   - **Red lines & tier tags (`Cols I, K`)**: `format_callout_cell(text)` — highlights warning phrases (`严禁`/`绝不可`/`切忌`/`极易误报`) in red, safe-zone phrases in green, and bracketed priority/tier tags (`【...】`) by severity.
   - **Logical unit derivation (`Sheet 3 Col E`)**: `format_unit_badge_cell(text)` — color-codes `【首建】` (Green), `【打补丁】` (Amber), `【加约束】` (Deep Orange), `【进阶扩展】` (Violet), with bold charcoal unit name on line 2.

## Layout & Output Guardrails

- **Automatic vs vertical merge heights**: `build_sheet_xml()` automatically computes row heights using the **summed width** of horizontally merged cells (`merges`), and skips vertically merged spans in single-row height estimation. For vertically merged blocks (`Sheet 2` L1/L2 or `Sheet 3` left feature columns), pass child row heights through `distribute_merged_block_heights()` so tall merged text never clips.
- **Control-char & sheet-name safety**: `xlsx_rich_builder.py` strips XML 1.0 illegal control characters automatically and rejects invalid Excel sheet names (>31 chars or `\ / ? * [ ] :`) and mismatched row/style lengths upfront.
- **Clean workspace**: Put temporary generator scripts and scratch files outside synced knowledge vaults; write only the final `.xlsx` to the target delivery path.

## Mandatory Two-Step Verification Workflow

Never hand back a generated `.xlsx` without completing both checks:

1. **Structural OOXML Integrity Check**
   Run `validate_xlsx(path)` (or `python scripts/xlsx_rich_builder.py --validate <path>`). It intentionally checks only real Excel-corruption invariants: XML well-formedness, valid sheet names, `styles.xml` count parity, style index bounds, and non-overlapping merges—never nitpicking prose wording.
2. **Visual Render Verification**
   Inspect rendered visual pages of **every modified sheet** using `read_file` with `SpreadsheetOptions` (`SheetIndex`, `ContentLayers: ["visual"]`, sliced in readable `VisibleCells` windows such as `A1:K9`, `A9:K17`, and `Sheet 3` `A1:F14`). Check for:
   - Zero clipped lines or excessive whitespace in merged blocks;
   - Accurate stage color-band alignment after row insertions/deletions;
   - Clear visual hierarchy and semantic badge colors (no accidental mis-coloring).
