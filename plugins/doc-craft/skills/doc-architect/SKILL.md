---
name: doc-architect
description: >-
  Design decision-ready document and presentation outlines using a four-layer
  persuasion stack (First Principles, Pyramid/MECE, SCQA/Golden Circle/Sparkline/Monroe,
  and Rule of Three/PREP). Use when the user needs to plan a report outline,
  storyline, executive proposal, tech review structure, or retrospective before
  drafting.
---

# Doc Architect: Layered Narrative & Outline Composer

Default AI outlines fail because they default to encyclopedic lists or chronological logs ("Background → Progress → Issues → Plan") instead of a decision-centered persuasion spine.

Treat frameworks as **four composable layers**, not a flat single-choice menu. Read [frameworks.md](./references/frameworks.md) for detailed mechanics and psychological levers, and [archetypes.md](./references/archetypes.md) for concrete blueprints.

## Step 1: Gather 4 Minimal Inputs

Before proposing a skeleton, confirm (or infer and state clearly if the user already gave them):

1. **Primary Audience**: Who reads or sits in the room? (Executives / Tech Committee / Cross-functional peers / External)
2. **Core Decision or Ask**: What must they approve, change, fund, or align on?
3. **Stakes / Tension**: What hurts right now or what happens if nothing changes?
4. **Format & Length**: Written memo/RFC, 1-pager, or talk/deck (and target duration)?

## Step 2: Compose the Four-Layer Stack

Build the outline by selecting components across all four orthogonal layers:

### Layer 1 — Thinking Engine (Optional)
- Turn on **First Principles** when the task involves architecture redesign, breakthrough proposals, cost/performance step-changes, or overturning legacy assumptions.
- Strip away "how we've always done it" to irreducible constraints (physics, cost, latency, org/business limits), then derive the recommendation upward.

### Layer 2 — Logical Base (Always On)
- Enforce the **Pyramid Principle**: lead with the governing conclusion/Ask, group supporting arguments into **MECE** buckets, and ensure every child point logically proves its parent.
- Respect **Cognitive Load (Miller's Law)**: target **3 pillars** (hard cap 4) per level so the reader builds mental folders immediately.

### Layer 3 — Opening Hook + Macro Narrative Arc (Scene-Selected)
- **Opening Hook**:
  - Default: **SCQA** (Situation → Complication → Question → Answer).
  - Time-starved executives: inverted **CSA** (Answer/Ask first → Situation & Complication).
  - Urgent pain-point push: **Counter-intuitive Metric / Cost-of-Inaction Hook** (triggers Zeigarnik Effect + Loss Aversion).
- **Macro Narrative Arc** (choose primary arc by objective):
  1. **Executive Decision / Budget / Approval** → *Pyramid Direct + Monroe's Motivated Sequence* (Attention/Ask → Need/Cost of inaction → Satisfaction/Solution → Visualization/ROI → Action checklist).
  2. **Strategy / Architecture / Tech Review** → *Golden Circle* (`Why` business goals & constraints → `How` option comparison & recommended architecture → `What` validation evidence & rollout milestones).
  3. **Change / Breakthrough / Vision** → *Sparkline* (alternate *What is* vs *What could be* to build contrast, ending on *New Bliss* + next action).
  4. **Retrospective / Progress Sync** → *Variance & Attribution* (RAG status vs target → controllable vs uncontrollable root causes → verified playbook → focused next-cycle actions).
  5. **Competitive / Deep Technical Teardown** → *First Principles → Layered Dissection → Gap-to-Disposition Matrix → P0/P1/P2 Action Roadmap* (with explicit static/dynamic `UNCONFIRMED` boundary registry).

### Layer 4 — Micro Expression (Always On)
- **Rule of Three**: Converge top-level pillars and key takeaways to 3 crisp points.
- **PREP** per section/slide: `Point` (governing claim) → `Reason` (why it holds) → `Example/Evidence` (metric, benchmark, incident) → `Point` (restate takeaway or decision implication).
- **Evidence Traceability**: Every claim—and every proposed acceptance target or threshold—must link to concrete data or facts. Mark missing proof or unbenchmarked targets explicitly as `[TBD: verify — <what metric/source is needed>]`.
- **First-Screen Budget & Anchor Separation**: Keep the opening TL;DR scannable (≤ 300–400 words / ≤ 3 buckets) and add a 3-line role-based reading guide for long docs (> 300 lines). Keep raw reverse-engineering offsets, hex masks, and 20+ node diagrams in tables, collapsible blocks, or appendices rather than burying main narrative sentences.

## Step 3: Deliver the Architecture Blueprint

Output a crisp blueprint containing:

1. **Selected Stack Summary**: One-line summary of the chosen layers (e.g., `First Principles + Pyramid/MECE + SCQA Hook + Golden Circle Arc`).
2. **Single-Sentence Storyline**: Numbered list of **action headlines** (one sentence per section) that tells the entire story if read alone.
3. **Section-by-Section Blueprint**: For each section, specify:
   - Role tag (`[Opening/Anchor]`, `[Tension/Need]`, `[Core Pillar]`, `[Evidence Peak]`, `[Risk & Mitigation]`, `[End/Ask]`)
   - PREP bullet sketch (max 3 sub-points)
   - Required evidence & `[TBD: verify]` gaps
4. **Psychological Check**: Confirm the **Opening Anchor**, **Evidence Peak**, and **Final Ask (Peak-End Rule)** are unmistakably sharp.

## Step 4: Handoff

Ask the user whether they want to:
- Adjust the stack or storyline,
- Move directly into full collaborative drafting with `doc-coauthoring`, or
- Translate the approved storyline into a slide script with `doc-to-deck`.
