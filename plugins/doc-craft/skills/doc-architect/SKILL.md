---
name: doc-architect
description: >-
  Design decision-ready document and presentation outlines across 6 archetypes
  using a four-layer persuasion stack (First Principles, Pyramid/MECE,
  SCQA/Golden Circle/Sparkline/Monroe/RCA, and Rule of Three/PREP) with strict
  density budgets and anti-scaffold-leakage discipline. Use when planning a
  proposal, RFC, teardown, incident RCA, retrospective, or deck storyline before
  drafting.
---

# Doc Architect: Layered Narrative & Outline Composer

Default AI outlines fail because they default to encyclopedic lists or chronological logs ("Background → Progress → Issues → Plan") instead of a decision-centered persuasion spine.

Treat frameworks as **four composable layers**, not a flat single-choice menu. Read [frameworks.md](./references/frameworks.md) for detailed mechanics, density budgets, and anti-scaffold-leakage rules, and [archetypes.md](./references/archetypes.md) for all six concrete blueprints.

## Step 1: Gather Minimal Inputs

Before proposing a skeleton, confirm (or infer and state clearly if the user already provided them):

1. **Primary Audience**: Who reads or sits in the room? (Executives / Tech Committee / Cross-functional peers / External)
2. **Core Decision or Ask**: What must they approve, contain, change, fund, or align on?
3. **Stakes / Tension**: What hurts right now or what happens if nothing changes?
4. **Format & Length**: Written memo/RFC/teardown/RCA, 1-pager, or talk/deck (and target duration)?
5. **Target Surface**: `Obsidian Vault` / `Git Repo Markdown` / `Standalone External or Cross-Team Deliverable` (governs heading track, anchor/wikilink syntax, and delivery hygiene: zero local `file:///` paths, personal usernames, or unsupported syntax in external deliverables).
6. **Series Context (Optional)**: Standalone anchor document vs sequel in an existing series (e.g., `x02` following `x01`). Sequels trigger **Series Light Mode**: link and reuse shared baselines/terminology instead of repeating them, and vary the opening structure to avoid cookie-cutter fatigue.

## Step 2: Compose the Four-Layer Stack

Build the outline by selecting components across all four orthogonal layers:

### Layer 1 — Thinking Engine (Optional)
- Turn on **First Principles** when the task involves architecture redesign, breakthrough proposals, cost/performance step-changes, or overturning legacy assumptions.
- Strip away "how we've always done it" to irreducible constraints (physics, cost, latency, org/business limits), then derive the recommendation upward. Keep "First Principles" as an internal lens—never print it as decorative jargon.

### Layer 2 — Logical Base (Always On)
- Enforce the **Pyramid Principle**: lead with the governing conclusion/Ask, group supporting arguments into **MECE** buckets, and ensure every child point logically proves its parent.
- Respect **Cognitive Load (Miller's Law)**: target **3 pillars** (hard cap 4) per level so the reader builds mental folders immediately.
- Enforce **Single Source of Truth (No-Repeat Rule)**: each layer has one strict job—TL;DR states verdict & Ask; overview/disposition matrices give terse pointers (`gap → decision/tier`); deep dissection and P0/P1/P2 roadmaps are the ONE place mechanisms and steps expand. Never plan duplicate prescriptions in both a matrix and a roadmap.

### Layer 3 — Opening Hook + Macro Narrative Arc (Scene-Selected)
- **Opening Hook**:
  - Default: **SCQA** (Situation → Complication → Question → Answer).
  - Time-starved executives / active incidents: inverted **CSA** (Verdict/Ask first → Situation & Complication).
  - Urgent pain-point push: **Counter-intuitive Metric / Status-Quo Loss Hook** (triggers Zeigarnik Effect + Loss Aversion).
- **Macro Narrative Arc** (choose primary arc across 6 archetypes):
  1. **Executive Decision / Budget / Approval** → *Pyramid Direct + Monroe's Motivated Sequence* (Verdict/Ask → Quantified Need → Solution → ROI Visualization → Action checklist).
  2. **Strategy / Architecture / Tech Review** → *Golden Circle* (`Why` business goals & constraints → `How` option comparison & recommended architecture → `What` validation & rollout milestones).
  3. **Change / Breakthrough / Vision** → *Sparkline* (alternate *What is* vs *What could be* to build contrast, ending on *New Bliss* + next action).
  4. **Retrospective / Progress Sync** → *Variance & Attribution* (RAG scorecard → controllable vs uncontrollable root causes → verified playbook → focused next-cycle actions).
  5. **Competitive / Deep Technical Teardown** → *Optional Myth-Busters / First-Principles Tensions → Layered Dissection → Terse Gap-to-Disposition Matrix → P0/P1/P2 Action Roadmap + `#1..#N` `UNCONFIRMED` Registry*. Keep Myth-Busters and First-Principles Tensions **optional** (use when overturning genuine misconceptions or writing a standalone anchor piece; skip or vary opening in Series Light Mode sequels).
  6. **Incident RCA & Response** → *Verdict & Immediate Containment Ask → Root-Cause Mechanism & Exact Affected Window → Trigger Chain & Controllable vs Uncontrollable Attribution → Tiered Plan (Containment / Permanent Fix / Systemic Hardening + External Comms) → Forensic Appendix*.

### Layer 4 — Micro Expression, Density & Discipline (Always On)
- **Rule of Three & PREP**: Converge top-level pillars to 3 crisp points; plan each section as `Point` (governing claim) → `Reason` (logic) → `Example/Evidence` (metric, benchmark, incident) → `Point` (decision tie-back).
- **Anti-Scaffold-Leakage**: Methodology terms (`First Principles`, `Cost of Inaction`, `irreducible tensions`, `1:1 parity`, `Stop-Doing`, `PoC Spike`, `guardrails`, `MECE`, `PREP`) are internal thinking scaffolds—dismantle them into natural domain language in section titles and prose, avoiding English-to-Chinese calques (e.g., `"三个不可约张力"`, `"不作为代价（Cost of Inaction）"`, `"1:1 映射闭环"`, `"明确不做清单（Stop-Doing）"`).
- **Dual-Track Heading Policy**:
  - *Proposals, exec memos, and decks*: crisp **Action Headlines** (short claims, never generic nouns).
  - *Long technical / knowledge-base docs* (e.g., Obsidian vaults with wikilink anchors): concise, link-stable **topic headings** paired with a **1-sentence bold Takeaway Lead** immediately below each heading.
- **Quantitative Density & Scannability Budgets**:
  - *First-Screen Budget*: **≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL** before the first `---` (including TL;DR, Ask, scope note, and 3-line role guide for long docs > 300 lines). Never put glossaries or terminology dumps on screen 1 (define briefly inline on first mention or place in an appendix).
  - *Table Density Budget*: **Max 4–5 columns**; **target ≤ 60–80 CJK chars (~40–50 English words)** per cell, **hard cap 120 CJK chars (~75 words)**. If content exceeds this, plan a compact index table (key/status/tier pointer) + structured subsections.
  - *Bold Restraint*: Target **≤ 3–4 bold spans per 1,000 CJK chars (~1–2 anchors per paragraph)**.
  - *Narrative vs Forensic Separation*: Push raw offsets, hex masks, stack traces, minute-by-minute logs, and 20+ node call graphs into appendices or collapsible blocks (only where supported by Target Surface).
- **Evidence Tag Discipline & `#N` Parity**:
  - `[TBD: verify — <metric/source>]`: **ONLY** for missing current facts, baselines, or unapproved/unbenchmarked thresholds—never for routine future execution or acceptance steps.
  - `UNCONFIRMED`: **ONLY** for unclosed static-analysis or external-research boundaries; plan a consolidated `#1..#N` registry with strict 100% bidirectional citation parity from body text (zero orphans).

## Step 3: Deliver the Architecture Blueprint

Output a crisp blueprint containing:

1. **Selected Stack & Surface Summary**: One-line summary of layers, Archetype (1–6), Target Surface, Heading Track, and Series Light Mode (if sequel).
2. **Single-Sentence Storyline**: Numbered list of **Action Headlines** (for proposals/memos/decks) or **Topic Headings + 1-Sentence Takeaway Leads** (for long technical/KB docs), written in natural domain language with zero leaked scaffold jargon.
3. **Section-by-Section Blueprint**: For each section, specify:
   - Role tag (`[Opening/Anchor]`, `[Tension/Need]`, `[Core Pillar]`, `[Evidence Peak]`, `[Risk & Mitigation]`, `[End/Ask]`, etc.)
   - PREP bullet sketch (max 3 sub-points) and single-source ownership (what expands here vs what only gets a pointer)
   - Required evidence, `[TBD: verify]` baseline gaps, and `UNCONFIRMED` boundary slots
4. **Psychological & Budget Check**: Confirm the **Opening Anchor** fits within the First-Screen budget, the **Evidence Peak** and **Final Ask (Peak-End Rule)** are sharp, and tables/matrices stay compact without duplicating roadmap prose.

## Step 4: Handoff

Ask the user whether they want to:
- Adjust the stack, heading track, or storyline,
- Move directly into drafting with `doc-coauthoring` (**Mode A Interactive** for greenfield docs, or **Mode B Evidence-to-Doc Synthesis** when source artifacts/logs already exist), or
- Translate the approved storyline into a slide script with `doc-to-deck`.
