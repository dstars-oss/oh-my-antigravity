# Doc Craft (v1.2.0)

`doc-craft` is an Antigravity plugin for structured, decision-ready document and presentation authoring. It delivers a four-stage suite backed by layered persuasion frameworks, quantitative readability budgets, dual-mode authoring, zero-context cold reading, and subtraction-driven executive review.

## Layered Methodology (Internal Scaffolds, Not Output Jargon)

Rather than treating frameworks as a flat single-choice menu, `doc-craft` composes four orthogonal layers:

1. **Thinking Engine (Optional)**: *First Principles* decomposition when challenging legacy assumptions or redesigning architectures.
2. **Logical Base (Always On)**: *Pyramid Principle* (conclusion first, top-down, MECE grouping) + *Cognitive Load* limits (≤ 3–4 chunks per level) + *Single Source of Truth* (no cross-section duplication).
3. **Opening + Macro Narrative Arc (Scene-Selected)**:
   - Opening Hook: *SCQA*, direct *CSA*, or counter-intuitive *Loss/Metric* hook.
   - Macro Arc: *Monroe's Motivated Sequence* (funding/approvals), *Golden Circle* (strategy/tech review), *Sparkline* (change/breakthrough), *Variance + Attribution* (retros/syncs), *Layered Teardown* (competitive/RE), or *Causal Attribution + Tiered Response* (incident RCAs).
4. **Micro Expression (Always On)**: *Rule of Three*, *PREP* (Point → Reason → Example/Evidence → Point), strict evidence traceability, and **Anti-Scaffold-Leakage** (dismantle framework terms into natural domain prose before publishing).

## Scannability, Density & Hygiene Standards (v1.2.0)

- **First-Screen Budget**: ≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL before the first `---` (TL;DR, Ask, scope note, and 3-line role guide). Never place glossaries on screen 1.
- **Table Density & Bold Restraint**: Max 4–5 columns; target ≤ 60–80 CJK chars (~40–50 English words) per cell, hard cap 120 CJK chars (~75 words) — use a compact index table + subsections for overflow. Target ≤ 3–4 bold spans per 1,000 CJK chars (~1–2 anchors per paragraph).
- **Single Source of Truth (No-Repeat Rule)**: TL;DR states verdict & Ask; overview/disposition matrices give terse pointers (`gap → decision/tier`); dissection and P0/P1/P2 roadmaps are the sole expansion point.
- **Dual-Track Headings**: Action Headlines for proposals, exec memos, and decks; concise topic headings + 1-sentence bold Takeaway Lead for long technical/knowledge-base docs (e.g., Obsidian vaults).
- **Evidence Tag Discipline**: `[TBD: verify]` only for missing current facts, baselines, or unapproved thresholds (never routine future execution/acceptance steps); `UNCONFIRMED` only for unclosed static/external research boundaries, with 100% bidirectional `#1..#N` citation parity.
- **Delivery Hygiene**: Adapt output to Target Surface (`Obsidian Vault`, `Git Repo Markdown`, or `Standalone External / Cross-Team`); strip local `file:///` paths, personal usernames, and unsupported syntax from external deliverables.

## Included Components

### Skills
- [`doc-architect`](./skills/doc-architect/SKILL.md): Composes a layered narrative skeleton and storyline across **6 core archetypes** (Executive Decision, Breakthrough/Change, Tech/RFC Review, Retro/Sync, Competitive/Deep Technical Teardown with optional Myth-Buster/First-Principles modules, and **Incident RCA & Response**), capturing Target Surface and optional Series Context (**Series Light Mode**).
- [`doc-coauthoring`](./skills/doc-coauthoring/SKILL.md): Dual-mode drafting workflow — **Mode A (Interactive Co-Authoring)** for greenfield docs and **Mode B (Evidence-to-Doc Synthesis)** fast track for source-backed teardowns and RCAs — enforcing Series Light Mode, density/no-repeat budgets, anti-scaffold-leakage, and delivery hygiene.
- [`doc-audit`](./skills/doc-audit/SKILL.md): Diagnoses and restructures existing drafts with subtraction-first compression, first-screen/table/bold density audits, cross-section deduplication, anti-scaffold-leakage, `#1..#N` parity checks, and delivery hygiene.
- [`doc-to-deck`](./skills/doc-to-deck/SKILL.md): Converts finalized docs or outlines into time-boxed, one-claim-per-slide storylines with CJK/English density caps, audience-natural copy, speaker notes, and executive Q&A defense kits.

### Subagents (With Subtraction Pass)
- [`doc-fresh-reader`](./agents/doc-fresh-reader.md): Zero-context cold reader testing comprehension, hidden assumptions, scaffold jargon leakage, `#1..#N` parity, misused `[TBD: verify]` tags, density overload, and **what to cut/simplify**.
- [`doc-exec-reviewer`](./agents/doc-exec-reviewer.md): Skeptical executive/tech-lead critic running buried-lede checks, **Subtraction & Scannability Audits** (requiring ≥ 2–3 concrete cut/merge targets), delivery hygiene checks, and adversarial Q&A prep.

### Rules
- [`rules/AGENTS.md`](./rules/AGENTS.md): Always-on routing, scannability budgets, anti-scaffold-leakage, evidence discipline, and delivery hygiene scoped strictly to document and presentation authoring tasks.
