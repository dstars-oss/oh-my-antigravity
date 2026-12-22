---
name: doc-audit
description: >-
  Diagnose, restructure, and distill existing drafts, reports, memos, or
  proposals using Minto Pyramid checks (buried-lede test, MECE audit, So-What
  evidence pass, de-jargoning, and executive compression). Use when the user
  already has a draft that feels scattered, long-winded, or unclear.
---

# Doc Audit: Diagnose, Restructure & Distill Existing Drafts

Use this skill when the user already has a draft, report, email, or proposal that needs sharper structure, stronger evidence, or executive compression. Consult [audit-checklist.md](./references/audit-checklist.md) for detailed rubrics and rewrite patterns.

## Step 0: Suitability Check (Avoid Over-Restructuring)

First verify whether Pyramid/persuasive restructuring actually fits the document:
- **Good fit**: Proposals, RFCs, status/quarterly reports, strategy memos, postmortem recommendations, executive emails.
- **Do NOT force Pyramid**: Pure incident timelines, step-by-step SOPs/runbooks, changelogs, or legal logs where chronological/procedural order is essential. In those cases, keep the sequence intact and only add a concise **TL;DR / Outcome box** at the top plus clarity edits.

## Step 1: Run Diagnostic Operations

Choose the requested operations—or run the full diagnostic suite by default:

1. **Buried-Lede & First-Screen Budget Test (`buried-lede`)**:
   - Locate where the actual core conclusion or Ask first appears.
   - Check whether the opening TL;DR has bloated into a "mini full document" (> 400 words or > 3–4 buckets of dense jargon). Propose a crisp 2–3 sentence **Top-of-Doc Verdict + Ask** (and a 3-line role guide for long reports).
2. **MECE, Hierarchy & Parity Audit (`mece-audit`)**:
   - Check headings and sibling bullets for overlaps, blind spots, or mixed abstraction levels.
   - Flag levels exceeding 4 sibling items and propose a clean **≤3-pillar** grouping.
   - Verify **diagnosis-to-prescription parity**: every major gap or blind spot surfaced in the analysis must map explicitly to a recommendation, Spike, fallback, or accepted residual risk (no silent drops, and never omit foundational prerequisites from P0).
3. **So-What, Evidence & Guardrail Pass (`so-what-evidence`)**:
   - Challenge every major claim with *"So what? Why does this matter to the decision?"*
   - Flag vague qualifiers ("zero overhead", "100% covered"), scope overreach beyond static/dynamic evidence, and unbenchmarked targets/parameters as `[TBD: verify — <missing proof>]`.
   - Check whether **Cost of Inaction** (Loss Aversion), **Rejected Alternatives**, and **Engineering Side-Effect Guardrails** (deadlocks, false-positive blowups, quota/DB impacts) are addressed honestly.
4. **De-Jargon, Anchor Hygiene & Audience Translation (`dejargon`)**:
   - When the audience is non-technical or cross-functional, translate internal acronyms and implementation minutiae into business/user outcomes; catch acronym collisions (one abbreviation carrying two meanings).
   - Separate narrative from forensic noise: move inline offsets, hex masks, and 20+ node diagrams into tables, collapsible blocks, or appendices, replacing main-body visuals with clean 6–8 node diagrams.
5. **Adversarial Q&A Stress Test (Optional)**:
   - For high-stakes docs, invoke the bundled `doc-exec-reviewer` sub-agent on the file to surface tough stakeholder objections and Q&A defense points.

## Step 2: Present Findings Before Destructive Rewrites

Report a compact diagnostic scorecard first:
- **Overall Diagnosis**: 1–2 sentences on the biggest structural bottleneck.
- **Top Findings** (grouped by operation, quoting exact sections/lines).
- **Proposed Target Mode** — ask or proceed with the mode the user requested:
  - **Mode A — Restructured Full Document**: Reorganize in place (using surgical edits or a revised copy) into a conclusion-first, MECE, PREP-tightened document.
  - **Mode B — One-Page Executive Brief**: Compress into a single-screen decision memo (Verdict + SCQA + 3 Pillars + Risks + Ask).
  - **Mode C — Action-First Email / Slack Summary**: 150–250 words: Subject line with verdict, 3-bullet rationale, exact Ask + deadline.

## Step 3: Execute & Verify

- Apply the chosen rewrite without fabricating any data not present in the source (preserve `[TBD: verify]` markers for gaps).
- Summarize what moved, what was cut (word/section reduction), and which `[TBD: verify]` items the author needs to fill in before sending.
