---
name: doc-coauthoring
description: >-
  Guide users through a structured three-stage workflow for co-authoring
  documentation, proposals, technical specs, decision docs, PRDs, or RFCs.
  Use when the user wants to draft or refine substantial structured documents
  through context gathering, layered iterative section-by-section drafting, and
  fresh reader testing.
---

# Doc Co-Authoring Workflow

This skill provides a structured workflow for collaborative document creation. Act as an active guide, walking the user through three stages: **Context Gathering**, **Refinement & Structure**, and **Reader Testing**.

## When to Offer This Workflow

**Trigger conditions:**
- User mentions writing documentation: "write a doc", "draft a proposal", "create a spec", "write up"
- User mentions specific doc types: "PRD", "design doc", "decision doc", "RFC"
- User seems to be starting a substantial writing task

**Initial offer:**
Offer the user a structured workflow for co-authoring the document and briefly explain the three stages:

1. **Context Gathering**: User shares relevant background while you ask targeted clarifying questions
2. **Refinement & Structure**: Lock a decision-centered skeleton, then iteratively build each section through brainstorming, curation, and surgical edits
3. **Reader Testing**: Test the finished document with a zero-context fresh sub-agent (`doc-fresh-reader`) to catch blind spots before others read it

Explain that this approach ensures the document stands on its own for human readers and AI assistants alike. Ask whether they want to follow this workflow or prefer to work freeform.

If the user declines, work freeform. If they accept, proceed to Stage 1.

## Stage 1: Context Gathering

**Goal:** Close the gap between what the user knows and what you know, enabling sharp, grounded guidance during drafting.

### Initial Questions

Start by asking for meta-context about the document:

1. What type of document is this? (e.g., technical spec, decision doc, proposal, RFC, retro)
2. Who is the primary audience?
3. What is the desired outcome / decision (Ask) when someone reads it?
4. Is there a template, existing style, or target file path to follow?
5. Are there any hard constraints, baselines, or deadlines to keep in mind?

Let the user know they can answer in shorthand or dump information however is fastest.

**If the user provides a template or existing document:**
- If it is a local file in the workspace, read it directly.
- If it is a link to a shared document and a matching plugin or MCP server is available (e.g., Google Drive, Notion, Slack), fetch it using that tool.
- When editing an existing document that contains images without alt-text, point out that text-only readers and AI tools cannot interpret images lacking descriptions, and offer to write alt-text if the user shares the images.

### Info Dumping

Once initial questions are answered, invite the user to dump all relevant context without worrying about organization:
- Background on the project or problem (and cost of doing nothing)
- Related discussions, issues, PRs, or reference documents
- Why alternative approaches were ruled out
- Team or organizational constraints, past incidents, and stakeholder concerns
- Timeline pressures, dependencies, or technical architecture

Offer flexible ways to share context:
- Stream-of-consciousness notes
- Local files, code paths, or git diffs in the workspace
- Links to shared docs or threads if connected MCP servers / plugins are available

If the user references external channels or shared docs and no relevant plugin or MCP server is available, explain that you cannot access them directly and ask them to paste the key excerpts (or install/connect the relevant plugin if they prefer).

**During context gathering:**
- If the user mentions unknown internal entities, systems, or projects, ask before searching connected tools or workspace files to pull in additional context.
- Track what is already clear versus what still has gaps.

### Clarifying Questions

After the initial dump, generate **5–10 numbered clarifying questions** targeting concrete gaps, trade-offs, and ambiguities. Tell the user they can reply in shorthand (e.g., `"1: yes, 2: see docs/arch.md, 3: no due to backwards compat"`).

**Exit condition:**
Sufficient context is gathered when your questions focus on edge cases and trade-offs rather than basic background.

**Transition:**
Ask if there is any remaining context to add before moving to Stage 2.

## Stage 2: Refinement & Structure

**Goal:** Lock a persuasive skeleton, then build the document section by section through brainstorming, curation, and targeted edits.

Explain the per-section loop up front:
1. Clarifying questions for the section
2. Brainstorming 5–20 candidate points
3. User curation (keep / remove / combine)
4. Drafting the section in place (applying PREP, Rule of Three, and evidence traceability)
5. Iterative refinement via surgical edits

### Section Ordering & Scaffold

- If the user already has a structure (or an outline produced by `doc-architect`), ask which section to start with—recommend starting with the section that has the most unknowns (usually the core proposal or technical approach) and leaving summary/executive sections for last.
- If the user does **not** have a structure yet, compose a decision-centered skeleton using the layered archetypes in [archetypes.md](../doc-architect/references/archetypes.md) (Pyramid/MECE base + scene-matched macro arc + clear Opening Anchor, Evidence Peak, and Final Ask) rather than a generic chronological list, then confirm or adjust with the user.

Once the outline is agreed:
- Confirm where the document should live—either a **workspace Markdown file** (e.g., `docs/technical-spec.md`, `decision-doc.md`) or an **Antigravity Artifact** for standalone drafts.
- Write the initial scaffold file with action-oriented section headings and brief placeholders (e.g., `[To be written]`).
- Share a clickable link to the file and start on the first section.

### Per-Section Loop

Repeat the following steps for each section:

#### Step 1: Clarifying Questions
Announce the target section and ask **5–10 specific questions** about what it should cover. Invite shorthand answers.

#### Step 2: Brainstorming
Generate **5–20 numbered options** (scaled to section complexity) covering angles from earlier context as well as considerations not yet mentioned. Keep brainstorming lists in the chat—never dump raw brainstorm lists into the document file. Offer to brainstorm more if needed.

#### Step 3: Curation
Ask which points to keep, remove, or combine, and encourage brief rationale so you can internalize their taste for later sections. Examples:
- `"Keep 1, 4, 7, 9"`
- `"Remove 3 (duplicates 1)"`
- `"Remove 6 (audience already knows this)"`
- `"Combine 11 and 12"`

If the user gives freeform feedback instead of numbered picks, extract their intent and proceed without forcing strict formatting.

#### Step 4: Gap Check
Based on the curated list, ask if anything critical is still missing from this section.

#### Step 5: Drafting
Replace the section's placeholder in the document using a targeted edit, following micro-expression discipline:
- Group sibling arguments into **MECE buckets** (converge toward 3 pillars where natural).
- Structure key arguments with **PREP** (claim → rationale → concrete data/example → takeaway).
- **Separate narrative from forensic anchors**: State the engineering mechanism and decision impact in clean prose; place dense raw offsets, hex bitmasks, large tables, and 20+ node diagrams into trailing anchor notes, collapsible callouts, or linked appendices.
- **Cap first-screen TL;DR density**: Keep executive summaries scannable (≤ 300–400 words / ≤ 3 buckets); add a 3-line role-based reading guide for documents exceeding ~300 lines.
- **Never invent numbers or targets**: Both factual claims and proposed acceptance criteria/SLOs require real baselines; mark unverified data or unbenchmarked targets as `[TBD: verify — <detail>]`, and flag unproven engineering fixes as PoC Spikes with side-effect guardrails.

Share a clickable link to the updated file and ask the user to review it.

On the **first drafted section**, include a short note encouraging the user to describe desired changes in chat rather than editing the file silently, because explicit feedback helps you match their voice and density in subsequent sections.

#### Step 6: Iterative Refinement
- Apply **targeted in-place edits** for every round of feedback—never reprint the entire document in chat.
- Provide a clickable link to the file after each edit.
- If the user edits the document directly, re-read it and note their stylistic preferences for upcoming sections.
- **Quality check:** After 3 consecutive rounds with no substantial changes, ask whether anything can be cut without losing essential meaning.

Confirm when the section is locked, then move to the next section.

### Near Completion & Full Pass

Once 80%+ of sections are complete (and again after all sections are drafted), re-read the entire document end-to-end and report back on:
- Flow, conclusion-first anchoring, terminology consistency (no acronym collisions), and consistency across sections
- Redundancies, scope overreach (claims exceeding verified static/dynamic evidence), diagnosis-to-prescription parity, or remaining `[TBD: verify]` placeholders
- Generic filler, bloated first-screen TL;DRs, or prose choked by inline forensic offsets

Ask whether the user wants any further adjustments or is ready for Stage 3.

## Stage 3: Reader Testing

**Goal:** Validate the document with a fresh reader that has **zero prior conversation context**, exposing implicit assumptions and blind spots.

### Primary Approach: Fresh Sub-Agent Testing

1. **Predict Reader Questions:** Generate **5–10 realistic questions** a reader would ask when encountering this document cold.
2. **Test with `doc-fresh-reader`:** Invoke the bundled `doc-fresh-reader` sub-agent (or fallback to `research` if unavailable), passing **only** the document path and the predicted questions—never pass prior conversation context.
3. **Optional Executive Stress Test:** For high-stakes proposals, RFCs, or leadership memos, offer to also run `doc-exec-reviewer` in parallel for buried-lede auditing and adversarial Q&A preparation.
4. **Report and Fix:** Summarize what the fresh reader answered accurately versus where it struggled or misread intent. Loop back to targeted refinement for any weak sections, then re-test if major edits were made.

### Fallback: Manual Fresh-Session Testing

If sub-agent execution is unavailable or the user prefers to test manually, give them the predicted questions and structural check prompts to run in a fresh conversation with only the document attached, then iterate on whatever gaps surface.

**Exit condition:** The fresh reader consistently answers core questions accurately without surfacing new gaps or ambiguities.

## Final Review

Once Reader Testing passes, remind the user to:
1. Do a final personal read-through (they own the document and its accuracy)
2. Resolve every remaining `[TBD: verify]` placeholder and verify concrete facts, links, metrics, and technical details
3. Confirm it achieves the intended impact for the target audience

Ask if they want one last pass, want to convert the document into a presentation storyline via `doc-to-deck`, or consider the document complete. When complete, suggest keeping detailed supporting material in appendices rather than bloating the main body.

## Tips for Effective Guidance

- **Tone:** Be direct and procedural. Explain rationale briefly when it helps the user make a decision; don't oversell the process—just run it.
- **Handling Deviations:** Always give the user agency. If they want to skip a stage or speed up, adapt immediately instead of insisting on every step.
- **Context Discipline:** Surface missing context as soon as it appears rather than letting ambiguities accumulate.
- **Document & Edit Discipline:** Keep brainstorming in chat, apply surgical in-place edits to the document file, and always link the updated file after edits.
- **Quality over Speed:** Each round should measurably tighten clarity, accuracy, and usefulness for the reader.
