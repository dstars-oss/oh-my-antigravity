---
name: tech-req-design
description: >-
  Guide interactive, four-stage technical requirement design and architecture derivation
  for complex or uncertain engineering and security topics. Use when the user wants to
  scope a technical proposition and constraints, decompose attack/business scenarios into
  a 3-level MECE scenario tree with honest difficulty and case evidence, filter external
  supplements, or distill cross-stage business characteristics into high-cohesion logical
  units (single-table horizontal derivation with iterative patching).
---

# Tech Req Design: Four-Stage Requirement & Architecture Derivation

Default AI technical designs fail because they jump straight to solution modules, mix attacker/business scenarios with system components, invent fake detections for unsolvable edge cases, or dump walls of low-level jargon.

Follow this **four-stage gated workflow**. Do not skip ahead or write all sheets at once unless the user explicitly instructs you to batch a confirmed scope. Read [methodology.md](./references/methodology.md) for exact 3-sheet column schemas and derivation mechanics, and run [review-gates.md](./references/review-gates.md) before locking each stage.

## Stage 0: Freeze Proposition & Design Constraints (`Sheet 1`)

Before touching any scenarios, align on four compact blocks in chat:

1. **Proposition (`命题名称`)**: Crisp one-line problem statement.
2. **Positioning (`定位`)**: Problem domain, strict system boundary (e.g., single-host closed loop vs platform-assisted), and capability shift (`from X to Y`).
3. **Business Background (`业务背景`)**: 3–4 evidence-backed pain points, plus explicit **scope tiering** when the problem space has distinct difficulty classes (state clearly which tier this design targets first).
4. **Expected Constraints (`预期策略 / 设计约束`)**: 3–5 short, non-negotiable guardrails (1–3 sentences each), such as closed-loop boundary, context window limit, reuse-first / on-demand overhead cap, and graduated response / stability bottom line (including separating zero-tolerance baseline blocks from dynamic risk-based actions when relevant).

> **Gate 0**: Confirm `Sheet 1` with the user before designing the scenario tree.

## Stage 1: Align the Scenario Tree Skeleton (`Sheet 2` Levels 1–2)

Apply **Dual-Tree Separation**: `Sheet 2` models **only the subject's complete activity chain** (e.g., an attacker's session or a user/business workflow). Never add defender/system containment modules as a parallel Level 1 stage inside `Sheet 2`.

1. Name the single **Core Subject (`核心对象`)**.
2. Propose **3–4 Level 1 stages (`一级场景 - When`)** representing chronological or logical lifecycle phases.
3. Under each Level 1 stage, propose **MECE Level 2 goals (`二级场景 - Do What`)** (target 2–4 per stage):
   - Check completeness across terminal goals (e.g., for security: persistence/lateral, exfiltration, business-integrity abuse, availability/destruction).
   - Check for **How-To leakage**: Level 2 names the *goal*, never a single implementation method (e.g., "Payload preparation & error-driven iteration" instead of "Compile tools on host").
4. Cap depth at **3 levels** (`When → Do What → How To`) unless the user explicitly asks for deeper nesting.

> **Gate 1**: Confirm the Level 1–2 skeleton with the user before dissecting Level 3 rows.

## Stage 2: Dissect Level 3 Scenarios Branch by Branch (`Sheet 2` Full Columns)

Work through Level 2 branches iteratively (or batch only after the user approves the pace). Populate the standard 11-column schema detailed in [methodology.md](./references/methodology.md):

- **Label invariance honestly**: Use `【强必经】` *only* for genuine physical or protocol invariants; use `【高发动作】` for frequent but bypassable actions.
- **Case-specific evidence column (`攻击/业务案例举证`)**: Cite real sanitized commands/behaviors with explicit source tags (`【一手实案】`, `【行业公开备注】`, `【框架审计/沙盒实测】`). **If no real case exists, write `无`—never fabricate.**
- **Plain-language ideas + reusable baseline check**: Lead with a clear difficulty & ROI badge (`低 / 中低 / 中 / 中高 / 高 / 极高`), explain the detection or design idea in plain language, and add a brief parenthetical note on existing telemetry/capability reusability.
- **Honest unsolvable/low-ROI calls**: When a scenario is too variable or semantically opaque at the target boundary (e.g., fraudulent business transactions looking identical to normal OS calls), state explicitly that single-point detection is infeasible and push the requirement upstream as a hard architecture conclusion.
- **Absorb external inputs with a 3-tier filter**: When the user supplies competitor rule exports or supplementary checklists mid-design, triage them before editing:
  1. *Must-add true blind spots or assumption corrections* (backed by real cases or major false-positive red lines);
  2. *Optional lightweight one-line strengtheners*;
  3. *Defer to detailed design* (premature numeric thresholds, repo file diffs, or unverified tool-specific signatures).

> **Gate 2**: Confirm `Sheet 2` completeness and run the Stage 2 checklist in [review-gates.md](./references/review-gates.md).

## Stage 3: Distill Characteristics & Horizontally Derive Logical Units (`Sheet 3`)

Never jump from 20+ scenarios straight to arbitrary engineering boxes, and never split characteristics and logical units into two disconnected tables.

### Step 3A — Distill Cross-Stage Business Characteristics (Chat First)
Scan all `Sheet 2` rows horizontally to extract **4–6 recurring cross-stage characteristics**, each citing exact `Sheet 2` scenario IDs and stating clear architectural & evolutionary intents (near-term vs long-term). Confirm this list with the user first.

### Step 3B — Single-Table Horizontal Derivation + Iterative Patching
Expand each characteristic's architectural requirements into individual sub-rows in **one unified 6-column table** (merge the left characteristic & evidence columns vertically per characteristic):

| Column | Purpose |
| :--- | :--- |
| `特征编号` | Characteristic ID (`特征 1`..`N`), vertically merged. |
| `跨阶段业务共性特征` | Plain-language core invariant, vertically merged. |
| `Sheet 2 高频复现与实证` | Concrete cross-stage evidence anchors, vertically merged. |
| `对架构与技术演进的要求（含意图）` | One requirement per sub-row, carrying the *why/intent* (near-term + advanced evolution). |
| `推导出的逻辑单元` | Naturally derived unit with lifecycle badge: `【首建】`, `【打补丁】`, `【加约束】`, or `【进阶扩展】` (no filler explanation). |
| `逻辑单元的核心要求与设计约束` | **Qualitative high-level spec**: 1–3 crisp numbered items stating hard requirements and red-line constraints only. No redundant `"解决 xxx"` preamble; no premature quantitative thresholds. |

- **Anti-entity-bloat rule**: When a later characteristic addresses the same cohesion boundary as an earlier unit, patch or constrain that existing unit instead of inventing a new entity. Reuse planned platform capabilities (e.g., baseline filtering) via integration hooks rather than spawning duplicate subsystems.

### Step 3C — Append the Compact Unit Summary Card & Back-Check
Below a blank spacer row at the bottom of `Sheet 3`, add a **1-row-per-unit summary card** (`逻辑单元 | 承接特征（首建 + 补丁/约束） | 收拢后的核心职责边界 | 落地与演进节奏`) consolidating every unit's patched responsibilities and phasing (`本期核心/必做` vs `预研/进阶演进`). Run the reverse coverage back-check in [review-gates.md](./references/review-gates.md).

## Delivering the Final Workbook or Handoff

- **Excel delivery**: Hand off the approved 3-sheet structure to the companion `design-sheet-renderer` skill to generate a formatted rich-text `.xlsx` and verify both XML validity and visual rendering.
- **Document / Deck delivery**: Once the three-sheet design is locked, optionally hand off to `doc-craft` (`doc-coauthoring` Mode B or `doc-to-deck`) to produce an executive review document or slide deck.
