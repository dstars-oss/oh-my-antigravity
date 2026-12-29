# Tech Design Craft (v1.0.0)

`tech-design-craft` is an Antigravity plugin for **upstream technical requirement design and architecture derivation**. It turns ambiguous, high-uncertainty technical or security research topics into decision-ready, falsifiable three-sheet specifications through gated human-AI co-design.

## Upstream / Downstream Pairing with `doc-craft`

- **`tech-design-craft` (Upstream — Think & Derive)**: Scope the proposition and hard constraints (`Sheet 1`), decompose the subject's activity chain into a 3-level MECE scenario tree with honest difficulty & evidence ratings (`Sheet 2`), distill cross-stage business characteristics, and derive high-cohesion logical units in a single horizontal table (`Sheet 3`) rendered as a polished rich-text Excel workbook.
- **`doc-craft` (Downstream — Write & Present)**: Take the finalized architecture and matrices from `tech-design-craft` and turn them into executive memos, RFCs, teardowns, or presentation slide scripts.

## Core Methodology (7 Battle-Tested Principles)

1. **Four-Stage Gated Co-Design**: Never dump a finished spec in one shot. Progress strictly through `Stage 0 (Proposition & Constraints)` → `Stage 1 (Level 1–2 MECE Skeleton)` → `Stage 2 (Branch-by-Branch Level 3 Dissection)` → `Stage 3 (Cross-Stage Characteristics → Single-Table Unit Derivation)`. Align in chat before updating the deliverable at each gate.
2. **Dual-Tree Separation & 3-Level Cap**: Keep the scenario tree (`Sheet 2`) strictly about the subject's activity chain (`When → Do What → How To`, capped at 3 levels unless explicitly requested). Never mix defender/system engineering modules into the scenario tree, and never leak `How To` details into Level 2 (`Do What`) titles.
3. **Radical Honesty & Realistic ROI**: Never invent case evidence (write `无` when absent and explicitly tag source tiers: firsthand incident / public note / audit & sandbox / engineering inference). Admit when a scenario is high-difficulty or single-point unsolvable (shifting defense upstream instead of writing brittle rules), and reserve `【强必经】` for genuine physical or protocol invariants.
4. **Plain Language First**: Express detection or solution ideas in clear, plain business language; mention low-level telemetry, APIs, or internal IDs only briefly in parentheses to evaluate reusability and engineering difficulty.
5. **Single-Table Horizontal Derivation + Iterative Patching**: In `Sheet 3`, keep business characteristics and derived logical units in one unified horizontal table. When a later characteristic hits an already-derived logical unit, mark it as `【打补丁】`, `【加约束】`, or `【进阶扩展】` instead of spawning overlapping entities. Close with a compact 1-row-per-unit summary card.
6. **Qualitative High-Level Constraints**: Keep high-level architectural constraints crisp and qualitative (1–3 short items per cell). Move intent into the left requirement column, strip redundant "解决 xxx" preambles, and defer premature quantitative thresholds or code-level parameters to detailed design.
7. **Zero-Dependency Rich-Text Excel Delivery + Visual Verification**: Generate multi-sheet `.xlsx` deliverables using pure Python stdlib OOXML with stage color bands, subtle zebra striping, inline rich-text semantic highlighting, monospace command lines, accurate merged-cell row heights, and mandatory XML + visual render verification.

## Included Components

### Skills
- [`tech-req-design`](./skills/tech-req-design/SKILL.md): Full 4-stage interactive requirement design workflow, dual-tree decomposition rules, 3-tier filtering for external supplementary checklists, and horizontal characteristic-to-unit derivation.
- [`design-sheet-renderer`](./skills/design-sheet-renderer/SKILL.md): Zero-dependency Python OOXML rich-text Excel workbook generator ([`xlsx_rich_builder.py`](./skills/design-sheet-renderer/scripts/xlsx_rich_builder.py)) with semantic styling presets, merged-block height estimation, XML integrity checks, and mandatory visual render inspection.

### Rules
- [`rules/AGENTS.md`](./rules/AGENTS.md): Scoped always-on guardrails active strictly during technical requirement scoping, scenario decomposition, and architecture derivation tasks.
