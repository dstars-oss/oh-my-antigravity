---
name: doc-audit
description: >-
  Diagnose, restructure, and distill existing drafts, reports, memos, or
  proposals using Minto Pyramid checks, subtraction and density budgets,
  anti-scaffold-leakage, evidence/citation parity, and delivery hygiene. Use
  when the user already has a draft that feels scattered, bloated, repetitive,
  or unclear.
---

# Doc Audit: Diagnose, Restructure & Distill Existing Drafts

Use this skill when the user already has a draft, report, email, or proposal that needs sharper structure, lean subtraction, stronger evidence discipline, or delivery cleanup. Consult [audit-checklist.md](./references/audit-checklist.md) for measurable rubrics and rewrite patterns.

## Step 0: Suitability Check (Avoid Over-Restructuring)

Verify whether Pyramid/persuasive restructuring fits the document and note its **Target Surface** (`Obsidian Vault`, `Git Repo Markdown`, or `Standalone External or Cross-Team Deliverable`):
- **Good fit**: Proposals, RFCs, status/quarterly reports, strategy memos, research teardowns, incident RCAs, executive emails.
- **Do NOT force Pyramid**: Pure chronological logs, step-by-step SOPs/runbooks, changelogs, or legal records. Keep sequence intact and add only a tight **TL;DR / Outcome box** plus clarity and subtraction edits.
- **Heading Track**: Keep short **Action Headlines** for proposals/memos/decks; preserve concise **topic headings + 1-sentence bold Takeaway Lead** for long technical/knowledge-base docs (e.g., Obsidian vaults).

## Step 1: Run Diagnostic Operations

Choose requested operations—or run the full diagnostic suite by default:

1. **Buried-Lede & First-Screen Budget Test (`buried-lede`)**:
   - Locate where the actual core conclusion or Ask first appears.
   - Measure total length before the first `---` (including TL;DR, Ask, scope note, and 3-line role guide): flag anything exceeding **`≤ 400–450 CJK chars` / `≤ 250–300 English words`**.
   - **Evict screen-1 glossaries**: Flag terminology tables or glossary dumps placed before `---`; move definitions inline on first mention or to an appendix.
2. **MECE, Cross-Section Deduplication & Single-Source-of-Truth Audit (`mece-audit`)**:
   - Check headings and sibling bullets for overlaps, gaps, mixed abstraction levels, and > 4 sibling items (propose `≤ 3` pillars).
   - **Cross-Section Deduplication**: Flag any point repeated **3+ times** across TL;DR, Myth-Busters, Matrices, Dissection, and Roadmap. Merge redundant prose duplicated between a 1:1 disposition matrix and P0/P1/P2 roadmap—enforce **Single Source of Truth** (TL;DR = verdict & Ask; matrices = terse `gap → decision/tier` pointers; dissection/roadmap = single expansion point).
   - Verify **diagnosis-to-prescription parity** (every surfaced gap maps to a concrete disposition; foundational prerequisites sit in P0) and **Dual-Track Headings**.
3. **Table Density & Bold Fatigue Check (`density-audit`)**:
   - **Table Density**: Flag tables exceeding **`4–5 columns`** (hard flag `> 5 cols`) or cells exceeding the target **`≤ 60–80 CJK chars (~40–50 EN words)`** and hard cap **`120 CJK chars (~75 EN words)`**. Convert prose-stuffed tables into a compact index table + structured subsections.
   - **Bold Fatigue**: Flag bold density exceeding **`3–4 bold spans per 1,000 CJK chars`** (~1–2 anchors per paragraph); strip decorative bolding so key takeaways pop.
4. **So-What, Evidence Tags & `#N` Parity Pass (`so-what-evidence`)**:
   - Challenge major claims with *"So what?"*; flag unsupported qualifiers ("zero overhead", "100% covered"), scope overreach, and unbenchmarked numbers.
   - **Evidence Tag Discipline**: Separate genuine `[TBD: verify]` gaps (missing current facts, baselines, or unapproved thresholds) from routine future action/acceptance items (strip misused `[TBD: verify]` tags from routine future steps). Restrict `UNCONFIRMED` strictly to unclosed static/external research boundaries.
   - **Bidirectional `#1..#N` Parity**: Verify 100% two-way match between body `#N` citations and consolidated registry entries—flag every orphan registry entry and every dangling/uncited body tag.
   - Check honest coverage of inaction risk, rejected alternatives, and engineering side-effect mitigations (in natural domain language).
5. **Anti-Scaffold-Leakage, De-Jargon & Delivery Hygiene (`dejargon`)**:
   - **Anti-Scaffold-Leakage**: Catch leaked methodology buzzwords and calques (e.g., `"三个不可约张力"`, `"Cost of Inaction"` / `"不作为代价"`, `"1:1 parity/映射"`, `"Stop-Doing"`, overuse of `"护栏/Spike/Gate"`, `First Principles`, `MECE`, `PREP`) and propose natural audience/domain rewrites.
   - **Audience Translation & Forensic Separation**: Translate internal acronyms for cross-functional readers; fix acronym collisions; move raw offsets, hex masks, and 20+ node diagrams into collapsible blocks (where supported) or appendices, pairing main text with 6–8 node overview diagrams.
   - **Delivery Hygiene**: Match the document's **Target Surface**—for standalone/external deliverables, catch local `file:///` paths, personal usernames or local repo links, and platform-mismatched syntax (e.g., Obsidian callouts or `[[wikilinks]]` in plain Markdown).
6. **Adversarial & Subtraction Sub-Agent Stress Test (Optional)**:
   - For high-stakes or long docs, invoke `doc-exec-reviewer` and/or `doc-fresh-reader` (both include an explicit **Subtraction Pass**) to surface tough stakeholder objections alongside concrete cut/merge targets.

## Step 2: Present Findings & Subtraction Plan Before Rewrites

Report a compact diagnostic scorecard before editing:
- **Overall Diagnosis**: 1–2 sentences on the biggest structural, repetition, or density bottleneck.
- **Top Findings**: Grouped by diagnostic operation, quoting exact sections/lines.
- **Concrete Subtraction Plan**: Explicitly list what will be **cut, merged, or evicted** (not just added)—e.g., repeated matrix/roadmap prose merged, screen-1 glossary moved, bloated cells split, scaffold jargon stripped—with an estimated net word/character reduction.
- **Proposed Target Mode** (all modes target net word reduction on bloated drafts):
  - **Mode A — Restructured & Tightened Full Document**: Reorganize in place (or as a revised copy) into a conclusion-first, Single-Source-of-Truth, budget-compliant document executing the concrete cuts and merges above for measurable net length reduction.
  - **Mode B — One-Page Executive Brief**: Aggressive subtraction into a single-screen decision memo (`≤ 400–450 CJK chars` / `≤ 250–300 EN words` above the fold: Verdict + SCQA + 3 Pillars + Risks + Ask).
  - **Mode C — Action-First Email / Slack Summary**: Compress to **150–250 English words** (or **~250–350 CJK chars**): Subject line with verdict, 3-bullet rationale, exact Ask + deadline.

## Step 3: Execute & Verify

- Apply the chosen rewrite without fabricating data (preserve genuine `[TBD: verify]` and `UNCONFIRMED` markers, remove misapplied `[TBD: verify]` on routine future tasks, and verify 100% bidirectional `#1..#N` parity and Delivery Hygiene).
- Summarize **net word/character reduction**, exact cuts and merges applied, sections relocated (e.g., screen-1 glossaries or wide tables), and remaining genuine `[TBD: verify]` gaps for the author.
