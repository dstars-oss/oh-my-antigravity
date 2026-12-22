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

1. **Buried-Lede Test (`buried-lede`)**:
   - Locate where the actual core conclusion or Ask first appears.
   - Quote the buried sentence and propose a crisp 2–3 sentence **Top-of-Doc Verdict + Ask** (SCQA or CSA).
2. **MECE & Hierarchy Audit (`mece-audit`)**:
   - Check headings and sibling bullets for overlaps, blind spots, or mixed abstraction levels.
   - Flag levels exceeding 4 sibling items and propose a clean **≤3-pillar** grouping.
3. **So-What & Evidence Pass (`so-what-evidence`)**:
   - Challenge every major claim with *"So what? Why does this matter to the decision?"*
   - Flag vague qualifiers ("faster", "better", "high risk") and unsupported numbers as `[TBD: verify — <missing proof>]`.
   - Check whether the **Cost of Inaction** (Loss Aversion) and **Rejected Alternatives** are made explicit.
4. **De-Jargon & Audience Translation (`dejargon`)**:
   - When the audience is non-technical or cross-functional, translate internal acronyms, implementation minutiae, and metrics into business/user outcomes.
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
