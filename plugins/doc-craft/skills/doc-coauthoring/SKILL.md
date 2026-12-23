---
name: doc-coauthoring
description: >-
  Guide users through a dual-mode workflow for co-authoring or synthesizing
  documentation, proposals, technical specs, decision docs, PRDs, RFCs,
  research teardowns, or incident RCAs. Supports interactive 3-stage
  co-authoring (Mode A) and fast-track evidence-to-doc synthesis (Mode B) with
  strict readability budgets, delivery hygiene, and subtraction-pass review.
---

# Doc Co-Authoring Workflow

This skill provides a structured, dual-mode workflow for creating decision-ready documents. Match the mode to how much source material already exists, enforce strict readability and no-repeat budgets, and validate the finished draft with zero-context reviewers.

## Choose an Authoring Mode

**Trigger conditions:**
- User wants to draft or synthesize a substantial document ("write a doc", "draft a proposal", "create a spec", "turn these notes/logs into a report")
- Specific doc types: PRD, RFC, design doc, decision doc, research teardown, postmortem, or incident RCA

Offer the fitting mode up front (or let the user work freeform):

- **Mode A — Interactive Co-Authoring** *(default for greenfield PRDs, RFCs, proposals, and decision docs)*:
  Walk through the 3-stage collaborative loop below (**Stage 1: Context Gathering → Stage 2: Refinement & Structure → Stage 3: Reader Testing**).
- **Mode B — Evidence-to-Doc Synthesis (Fast Track)** *(for research teardowns, incident RCAs, and source-backed reports where logs, dumps, or reverse-engineering reports already exist)*:
  Skip section-by-section brainstorming and converge in 5 tight steps:
  1. **Ingest & Lock Evidence**: Read all provided sources; separate verified facts/metrics from open gaps (`[TBD: verify]` for missing current baselines or unapproved thresholds; `UNCONFIRMED` for unclosed static/external research boundaries).
  2. **Confirm Scope, Surface & Skeleton**: Confirm primary audience, **Target Surface** (`Obsidian Vault` / `Git Repo Markdown` / `Standalone External or Cross-Team Deliverable`), **Series Context** (standalone vs sequel), and outline from the 6 archetypes in [archetypes.md](../doc-architect/references/archetypes.md) (including Archetype 6 for Incident RCA & Response and optional modules in Archetype 5).
  3. **Single-Pass Full Draft**: Write the complete draft in one pass honoring every budget in **Drafting Budgets & Hygiene** below (First-Screen cap, Single Source of Truth, table/bold caps, Dual-Track Headings, Anti-Scaffold-Leakage, and evidence tag discipline).
  4. **Automated Review + Subtraction Pass**: Run `doc-fresh-reader` and `doc-exec-reviewer` in parallel with zero prior conversation context—explicitly including their **Subtraction Pass** to cut bloat, repetition, and leaked framework jargon.
  5. **Surgical Convergence**: Apply targeted fixes and subtraction edits, verify **Delivery Hygiene** (see **Final Review**), and present the final draft with a clickable file link.

If the user declines both structured modes, work freeform. If they choose Mode A, proceed to Stage 1.

## Stage 1: Context Gathering (Mode A)

**Goal:** Close the gap between what the user knows and what you know, enabling sharp, grounded guidance during drafting.

### Initial Questions

Start by asking for meta-context about the document:

1. What type of document is this? (e.g., proposal, RFC, technical spec, decision doc, retro, teardown, incident RCA)
2. Who is the primary audience?
3. What is the desired outcome / decision (Ask) when someone reads it?
4. **Target Surface & template**: Where will this live—`Obsidian Vault`, `Git Repo Markdown`, or `Standalone External or Cross-Team Deliverable`—and is there an existing template or target file path?
5. **Series Context**: Is this a standalone piece or a sequel in a multi-doc series (e.g., `x02` following `x01`)?
6. Are there hard constraints, baselines, or deadlines to keep in mind?

Let the user know they can answer in shorthand or dump information however is fastest.

### Target Surface & Delivery Hygiene

Capture the **Target Surface** early so formatting and links stay clean from the first draft:
- **`Obsidian Vault`**: Vault-relative `[[wikilinks]]`, callouts, and stable topic headings are allowed.
- **`Git Repo Markdown`**: Standard GitHub-flavored Markdown and repo-relative links only.
- **`Standalone External or Cross-Team Deliverable`**: Enforce strict delivery hygiene—**zero** local machine `file:///` paths, **zero** personal usernames or local repo links, and **no** unsupported platform-specific syntax (strip Obsidian callouts and `[[wikilinks]]` for plain Markdown targets).

### Series / Sequel Light Mode

When drafting a sequel in a multi-doc series (e.g., `x02` following `x01`):
- Link and reuse shared baselines, terminology, and prior context instead of repeating them.
- Vary the opening structure (and skip optional Myth-Buster or First-Principles sections when unnecessary) rather than repeating identical boilerplate across installments.

**If the user provides a template or existing document:**
- If it is a local file in the workspace, read it directly.
- If it is a link to a shared document and a matching plugin or MCP server is available (e.g., Google Drive, Notion, Slack), fetch it using that tool.
- When editing an existing document that contains images without alt-text, note that text-only readers and AI tools cannot interpret undescribed images and offer to add alt-text.

### Info Dumping

Once initial questions are answered, invite the user to dump all relevant context without worrying about organization:
- Background on the project or problem (and the real cost of staying on the current path)
- Related discussions, issues, PRs, logs, or reference documents
- Why alternative approaches were ruled out
- Team or organizational constraints, past incidents, and stakeholder concerns
- Timeline pressures, dependencies, or technical architecture

Offer flexible ways to share context (stream-of-consciousness notes, local files/code paths/git diffs, or shared links via connected MCP servers/plugins). If a referenced external tool has no connected plugin/MCP server, ask the user to paste key excerpts.

**During context gathering:**
- Ask before searching connected tools or workspace files for unknown internal entities or systems.
- Track verified facts versus open gaps.

### Clarifying Questions

After the initial dump, generate **5–10 numbered clarifying questions** targeting concrete gaps, trade-offs, and ambiguities. Invite shorthand replies (e.g., `"1: yes, 2: see docs/arch.md, 3: no due to backwards compat"`).

**Exit condition:** Questions focus on edge cases and trade-offs rather than basic background. Ask if any context remains before moving to Stage 2.

## Stage 2: Refinement & Structure (Mode A)

**Goal:** Lock a decision-centered skeleton, then build the document section by section through brainstorming, curation, and surgical edits.

Explain the per-section loop up front:
1. Clarifying questions for the section
2. Brainstorming 5–20 candidate points
3. User curation (keep / remove / combine)
4. Drafting the section in place under strict density and hygiene budgets
5. Iterative refinement via surgical edits

### Section Ordering & Scaffold

- If the user already has a structure (or an outline from `doc-architect`), ask which section to start with—recommend starting with the highest-unknown section (usually the core proposal or technical design) and writing executive summary/TL;DR last.
- If the user does **not** have a structure yet, compose a decision-centered skeleton using the **6 archetypes** in [archetypes.md](../doc-architect/references/archetypes.md) (including Archetype 6 for Incident RCA & Response and optional modules in Archetype 5; apply **Series / Sequel Light Mode** when continuing a series), then confirm or adjust.

Once the outline is agreed:
- Confirm where the document should live—a **workspace Markdown file** (e.g., `docs/technical-spec.md`) or an **Antigravity Artifact**.
- Write the initial scaffold file using **Dual-Track Headings**:
  - **Proposals, executive memos, and decks**: crisp short **Action Headlines** (complete claims).
  - **Long technical / knowledge-base docs** (e.g., Obsidian vaults with wikilink anchors): concise **topic headings** paired with a **1-sentence bold Takeaway Lead** immediately below the heading.
- Share a clickable link to the file and start on the first section.

### Per-Section Loop

Repeat the following steps for each section:

#### Step 1: Clarifying Questions
Announce the target section and ask **5–10 specific questions** about what it should cover. Invite shorthand answers.

#### Step 2: Brainstorming
Generate **5–20 numbered options** (scaled to section complexity) covering angles from earlier context plus considerations not yet mentioned. Keep brainstorm lists in chat—never dump raw lists into the document file.

#### Step 3: Curation
Ask which points to keep, remove, or combine, and encourage brief rationale (e.g., `"Keep 1, 4, 7; Remove 3 (duplicates 1); Combine 11 and 12"`). If the user gives freeform feedback, extract their intent without forcing numbered syntax.

#### Step 4: Gap Check
Based on the curated list, ask if anything critical is still missing from this section.

#### Step 5: Drafting (Drafting Budgets & Hygiene — Applies to Mode A & Mode B)
Replace the section placeholder with a targeted edit (or draft the full document in Mode B), strictly honoring these rules:
- **MECE & PREP**: Group sibling arguments into MECE buckets (converge toward 3 pillars); structure key claims via claim → rationale → concrete evidence → takeaway.
- **First-Screen Budget**: Keep everything before the first `---` to **`≤ 400–450 CJK chars` / `≤ 250–300 English words` TOTAL** (including TL;DR, Ask, scope note, and a 3-line role guide for docs > ~300 lines). Never put glossaries or terminology tables on screen 1—define terms briefly inline on first mention or move them to an appendix.
- **Single Source of Truth (No-Repeat Rule)**: Give each layer one strict job—TL;DR states the verdict & Ask; overview/disposition matrices give terse pointers (`gap → decision/tier`); deep dissection and P0/P1/P2 roadmaps are the **single** expansion point for mechanisms and steps. Never duplicate full prescriptions in both a 1:1 matrix and the roadmap.
- **Table Density Budget**: Max **`4–5 columns`**; target **`≤ 60–80 CJK chars (~40–50 English words)`** per cell, hard cap **`120 CJK chars (~75 English words)`**. When content exceeds this, replace prose-stuffed tables with a compact index table + structured subsections.
- **Bold Restraint**: Target **`≤ 3–4 bold spans per 1,000 CJK chars`** (~1–2 anchors per paragraph) to avoid bold fatigue.
- **Anti-Scaffold-Leakage**: Dismantle internal thinking scaffolds (`First Principles`, `Cost of Inaction`, `irreducible tensions`, `1:1 parity`, `Stop-Doing`, `PoC Spike`, `guardrails`, `MECE`, `PREP`) into natural domain language in final prose—especially avoid English-to-Chinese framework calques.
- **Dual-Track Headings**: Short Action Headlines for proposals/memos/decks; concise topic headings + 1-sentence bold Takeaway Lead for long technical/knowledge-base docs.
- **Narrative vs Forensic Separation**: State mechanism and decision impact in clean prose; place raw offsets, hex bitmasks, large dumps, and 20+ node diagrams into trailing anchor notes, collapsible blocks (where supported by Target Surface), or appendices (keep main-body diagrams to 6–8 nodes).
- **Evidence Tag Discipline & `#N` Parity**: Never invent numbers or thresholds.
  - Use `[TBD: verify — <detail>]` **ONLY** for missing current facts, baselines, or unapproved thresholds—never for routine future action items or standard acceptance steps.
  - Use `UNCONFIRMED` **ONLY** for unclosed static/external research boundaries.
  - Maintain strict **bidirectional `#1..#N` citation parity** between body references and consolidated registry entries (zero orphan registry entries, zero dangling body refs).

Share a clickable link to the updated file and ask the user to review it. On the **first drafted section** in Mode A, invite the user to describe edits in chat so you can learn their voice and density preferences.

#### Step 6: Iterative Refinement
- Apply **targeted in-place edits** for every round of feedback—never reprint the entire document in chat—and link the file after each edit.
- If the user edits the file directly, re-read it to match their voice in later sections.
- **Subtraction check**: After 3 consecutive rounds with no substantial changes, ask what can be cut or merged without losing essential meaning.

Confirm when the section is locked, then move to the next section.

### Near Completion & Full Pass

Once 80%+ of sections are complete (and again after all sections are drafted), re-read the entire document end-to-end and audit against every budget before Stage 3:
- **First-Screen Budget**: `≤ 400–450 CJK chars` / `≤ 250–300 English words` total before the first `---`; zero glossaries on screen 1.
- **Single Source of Truth & Subtraction**: Flag and merge any claim or prescription repeated across TL;DR, matrices, dissection, and roadmap (especially 1:1 matrix vs P0/P1/P2 duplication).
- **Table Density & Bold Restraint**: No table > 5 cols, no cell > 120 CJK chars (~75 words), bold spans `≤ 3–4 per 1,000 CJK chars`.
- **Anti-Scaffold-Leakage & Headings**: No leaked framework buzzwords/calques; consistent Dual-Track Headings; Series Light Mode honored for sequels.
- **Evidence & Citation Parity**: Genuine `[TBD: verify]` vs `UNCONFIRMED` vs plain future tasks cleanly separated; 100% bidirectional `#1..#N` parity (zero orphans); diagnosis-to-prescription parity intact; no acronym collisions or inline forensic noise.

Ask whether the user wants adjustments or is ready for Stage 3.

## Stage 3: Reader Testing

**Goal:** Validate the document with zero-context readers to catch blind spots, bloat, and scaffold leakage before others see it.

### Primary Approach: Fresh Sub-Agent Testing + Subtraction Pass

1. **Predict Reader Questions**: Generate **5–10 realistic questions** a reader would ask when encountering the document cold.
2. **Test with `doc-fresh-reader`**: Invoke `doc-fresh-reader` (fallback to `research` if unavailable), passing **only** the document path and predicted questions—never prior conversation context.
3. **Executive & Subtraction Stress Test**: Run `doc-exec-reviewer` in parallel—automatically in **Mode B**, and recommended for high-stakes proposals/RFCs/memos in **Mode A**. Both subagents run an explicit **Subtraction Pass** flagging concrete cut/merge targets, budget violations, and scaffold leakage alongside blind spots and adversarial Q&A.
4. **Converge**: Apply surgical fixes and subtraction edits to resolve weak sections, repeats, and hygiene issues; re-test if structural edits were substantial.

### Fallback: Manual Fresh-Session Testing

If sub-agents are unavailable or the user prefers manual testing, provide the predicted questions and structural/subtraction check prompts to run in a fresh conversation with only the document attached, then iterate on surfaced gaps.

**Exit condition:** Fresh readers answer core questions accurately with zero unresolved structural gaps, citation orphans, or budget overruns.

## Final Review

Once Reader Testing passes, guide the user through a crisp sign-off checklist:
1. **Personal read-through**: The user owns the final accuracy and voice.
2. **Evidence & `#N` check**: Resolve every genuine `[TBD: verify]` placeholder and confirm strict bidirectional `#1..#N` citation parity.
3. **Delivery Hygiene Check** (matching Target Surface): For standalone/external deliverables, confirm **zero** local machine `file:///` paths, **zero** personal usernames or local repo links, and **zero** unsupported platform-specific syntax (e.g., Obsidian callouts or `[[wikilinks]]` in plain Markdown).
4. **Next step**: Ask if they want one final pass, want to convert the document into a presentation script via `doc-to-deck`, or consider it complete.

## Tips for Effective Guidance

- **Tone**: Direct and procedural; explain rationale briefly when helpful, don't oversell the workflow.
- **Agency**: Adapt immediately if the user wants to switch between Mode A and Mode B or skip steps.
- **Edit Discipline**: Keep brainstorming in chat, apply surgical in-place edits, and link the updated file every time.
- **Subtract to Clarify**: Each refinement pass should make the document sharper and leaner, not longer.
