---
name: doc-to-deck
description: >-
  Translate a finalized document, proposal, outline, or notes into a time-boxed
  presentation storyline with one-claim-per-slide action titles, functional slide
  tags, speaker notes, and executive Q&A defense. Use before rendering slides in
  Slidev, PowerPoint, or Google Slides.
---

# Doc-to-Deck: Storyline, Pacing & Speaker Script Translator

Good slides are **not** shrunken documents. This skill decouples *narrative & evidence planning* from *visual rendering*—producing a tight, reviewable slide script that can then be handed directly to `slidev-sketch` (or any presentation tool). See [pacing-and-tags.md](./references/pacing-and-tags.md) for duration budgets, density/table caps, functional tags, and Slidev handoff guidance.

## Step 1: Lock Presentation Parameters

Confirm (or infer and state clearly):
1. **Source Material**: Local file path or pasted document/outline.
2. **Duration**: `5 min` / `15 min` / `30 min` / `45 min` (sets the hard slide budget).
3. **Audience & Room Dynamic**: Executive sign-off, tech review, all-hands talk, or pre-read deck.
4. **Desired Outcome (Ask)**: Exact decision or action expected when the last slide ends.
5. **Target Renderer** (optional): Markdown script only, `slidev-sketch` (`slides.md`), or PPT/Google Slides outline.

## Step 2: Build the Action-Title Storyline First

Before writing any slide bodies, produce a **numbered list of slide titles only** and verify:
- **Horizontal Flow Test**: Reading *only* the titles from Slide 1 to Slide N tells the entire argument coherently without reading a single bullet.
- **One Claim Per Slide**: Every title is a complete takeaway sentence (short action headline), never a lazy topic label ("Architecture", "Metrics", "Summary").
- **Anti-Scaffold-Leakage**: Write slide titles and copy in crisp audience/domain language—never put internal methodology labels (`First Principles`, `Cost of Inaction`, `irreducible tensions`, `1:1 parity`, `Stop-Doing`, `MECE`, `PREP`) onto slides.
- **Strict Slide Budget**: Match the duration budget in [pacing-and-tags.md](./references/pacing-and-tags.md). Excess detail moves to **Appendix / Backup Slides**.
- **Peak-End Architecture**: Explicitly designate:
  - Slide 1–2: **Opening Anchor / Hook** (SCQA, CSA, or sharp status-quo cost contrast)
  - Mid-to-late slide: **Evidence Peak** (`[Peak]` — the single most memorable proof/contrast)
  - Final main slide: **Concrete Ask** (`[Ask]` — decision, owners, dates)

Ask the user to confirm or tweak the title-only Storyline if the deck is ≥ 10 slides (or proceed directly if they asked for a full draft in one shot).

## Step 3: Expand Into Slide-by-Slide Blueprint

For every slide, output a compact structured block:

```markdown
### Slide <N> — <Action Title> `[<Functional Tag>]`
- **Core Message**: <1 sentence — what the audience must believe after this slide>
- **Visual / Layout Hint**: <e.g., 2-column What-is vs What-could-be, 3-card pillar grid, compact ≤4-col matrix, single hero metric>
- **On-Slide Content** (strictly ≤ 35–50 EN words / ≤ 60–80 CJK chars, or 1 visual + 3 short bullets):
  - ...
- **Evidence / Data**: <Exact figure/source from doc, or `[TBD: verify]` for genuine missing baselines/thresholds>
- **Speaker Notes**: <Natural spoken transition + nuance that is NOT printed on the slide>
```

Enforce slide density and language discipline throughout:
- **On-Slide Density Cap**: Strictly **`≤ 35–50 English words`** / **`≤ 60–80 CJK chars`** per main slide (or 1 visual + 3 short bullets). Put detailed explanation in **Speaker Notes**.
- **Slide Table Limit**: Keep on-slide tables to **`≤ 4 columns`** with terse cell labels—never paste prose-stuffed document tables onto slides; move wide comparisons or raw specs to **Appendix Slides**.
- **Anti-Scaffold-Leakage**: Keep every on-slide headline, label, and bullet in natural audience phrasing rather than framework jargon.
- **Contrast**: Where advocating change, alternate `[Contrast]` slides (*What is* vs *What could be*) to sustain attention.

## Step 4: Add Defense & Alignment Kit

Append three lightweight sections after the main deck:
1. **Appendix / Backup Slides**: 2–4 anticipated deep-dive slides (methodology, raw benchmarks, detailed cost table, rejected options).
2. **Executive Q&A Defense Bank**: 5–8 likely tough questions + crisp 2-sentence answers (optionally invoke `doc-exec-reviewer` on the source doc to stress-test).
3. **Pre-Meeting Alignment Checklist**: Key stakeholders to pre-brief before the meeting so the room has no cold surprises.

## Step 5: Optional Renderer Handoff

If the user wants to render the deck immediately into an interactive hand-drawn web presentation, offer to hand the approved storyline off to the installed `slidev-sketch-deck` / `slidev` skills to generate `slides.md`.
