# Six Core Document & Presentation Archetypes

Use these blueprints as starting scaffolds. Before publishing, dismantle all internal methodology terms (`SCQA`, `MECE`, `First Principles`, `Cost of Inaction`, `irreducible tensions`, `1:1 parity`, `Stop-Doing`, `PoC Spike`, `guardrails`, `PREP`) into natural domain language.

## Dual-Track Heading Policy & Shared Budgets

- **Heading Track A — Action Headlines** *(Proposals, exec memos, and decks: Archetypes 1, 2, 4)*: Write every section title as a crisp, concrete claim (never generic nouns like "Background" or "Next Steps").
- **Heading Track B — Topic Heading + Takeaway Lead** *(Long technical & knowledge-base docs: Archetypes 3, 5, 6 — e.g., Obsidian vaults with wikilink anchors)*: Keep headings concise and link-stable, paired with a **1-sentence bold Takeaway Lead** immediately beneath each heading. (Switch to Track A if condensing into a short exec memo.)
- **First-Screen Budget**: **≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL** before the first `---` (TL;DR, Ask, scope note, and 3-line role guide). Never put glossaries on screen 1.
- **Table & Bold Budgets**: Max **4–5 columns**; target **≤ 60–80 CJK chars (~40–50 English words)** per cell, hard cap **120 CJK chars (~75 words)** (overflow → compact index table + structured subsections). Keep bold emphasis to **≤ 3–4 spans per 1,000 CJK chars (~1–2 anchors per paragraph)**.
- **Single Source of Truth (No-Repeat Rule)**: TL;DR states verdict & Ask; overview/disposition matrices give terse pointers (`gap → decision/tier`); deep dissection and roadmaps are the ONE place mechanisms and steps expand.

---

## Archetype 1: Executive Decision / Proposal / Budget Ask
- **Goal**: Secure a fast Yes/No, headcount, or budget decision.
- **Stack**: `Pyramid/MECE + CSA or SCQA Opening + Monroe's Motivated Sequence + PREP`
- **Psychology**: Cognitive Load, Anchoring, Loss Aversion, Peak-End.
- **Heading Track**: Action Headlines.

### Blueprint
1. **`[Opening/Anchor]` "Approve [Decision] by [Date] to [Core Outcome]"**: Executive verdict, owner, deadline, and 1-sentence recommendation within the First-Screen budget.
2. **`[Tension/Need]` "Staying on [Status Quo] Costs [Quantified Loss/Risk]"**: Shared baseline + quantified ongoing drag if nothing changes (`[TBD: verify]` if current baseline is unmeasured).
3. **`[Core Pillars]` "[Pillar 1 / 2 / 3 Claim Proving the Recommendation]"**: Up to 3 non-overlapping supporting claims, each structured via claim → logic → proof → decision tie-back.
4. **`[Evidence Peak]` "[Proposal] Delivers [Benchmark / ROI] with [Bounded Trade-off]"**: Single strongest financial model, benchmark, or before/after comparison.
5. **`[Risk & Mitigation]` "[Top Risk] Is Contained by [Concrete Safeguard & Fallback]"**: Preempt top 3 objections with operational limits and rollback paths.
6. **`[End/Ask]` "Sign-Off Needed on [Budget / Headcount] to Hit [Day-30 Milestone]"**: Exact approvals, owners, resources, and first 30-day milestone.

---

## Archetype 2: Change / Pain-Point Breakthrough / Vision
- **Goal**: Overcome inertia and mobilize buy-in for a major shift or architectural rethink.
- **Stack**: `First Principles + Pyramid/MECE + Status-Quo Loss Hook + Sparkline Arc + PREP`
- **Psychology**: Zeigarnik Effect, Loss Aversion, Narrative Transportation & Contrast.
- **Heading Track**: Action Headlines.

### Blueprint
1. **`[Opening/Hook]` "[Current Bottleneck] Is Burning [Quantified Metric] Today"** (*What is*): Quantified reality that breaks complacency inside the First-Screen budget.
2. **`[Contrast]` "[Target Architecture / Model] Unlocks [Concrete Future State]"** (*What could be*): Tangible picture of the post-change operating state.
3. **`[Root Cause]` "Patching [Symptom] Fails Because [Underlying Constraint] Blocks Scale"**: Strip away surface workarounds; expose the real bottleneck or outdated assumption in plain domain terms.
4. **`[Solution Contrast]` "[Shift 1 / 2 / 3] Replaces [Old Limit] with [New Mechanism]"**: Oscillate current limitation vs new mechanism across up to 3 focused shifts.
5. **`[Evidence Peak]` "[Pilot / Prototype] Cut [Pain Metric] by [X%] in [Scope]"**: Benchmark, pilot win, or industry precedent proving feasibility.
6. **`[End/New Bliss]` "Start with [Low-Regret Pilot] in [Timeframe] to Reach [New Normal]"**: Sustained target state + concrete immediate pilot Ask.

---

## Archetype 3: Technical Design / Architecture Review (RFC / Design Doc)
- **Goal**: Build engineering trust, surface trade-offs honestly, and pass design review cleanly.
- **Stack**: `Optional First Principles + Pyramid/MECE + SCQA Opening + Golden Circle (Why→How→What) + PREP`
- **Psychology**: Golden Circle alignment, Authority/Social Proof (benchmarks & constraints).
- **Heading Track**: Concise Topic Heading + 1-Sentence Bold Takeaway Lead.

### Blueprint
1. **`[Opening/Anchor]` Summary & Review Ask** — *Takeaway Lead + First-Screen TL;DR*: What we are building, why now, and what specific sign-off or feedback is requested (within First-Screen budget).
2. **`[Why]` Goals, Non-Goals & Hard Constraints** — *Takeaway Lead*: Scale, latency, SLO, cost, security, and explicit out-of-scope boundaries.
3. **`[How — Options]` Design Alternatives** — *Takeaway Lead + Compact Comparison Table* (≤ 4–5 cols, terse cells): Side-by-side comparison of 2–3 viable options (including status quo) against the constraints above, with brief rejection rationales expanded below if needed.
4. **`[How — Architecture]` Proposed Architecture** — *Takeaway Lead*: Core components, data flow, failure modes, and key invariants (push deep schemas and payload specs to Appendix).
5. **`[Evidence Peak]` Validation & Rollout Safety** — *Takeaway Lead*: Load tests, benchmarks, migration safety, rollback path, and observability thresholds (`[TBD: verify]` for unbenchmarked baselines; routine future load tests stay normal milestones).
6. **`[What — Rollout]` Implementation Plan & Ownership** — *Takeaway Lead*: Delivery phases, cross-team dependencies, owners, and launch criteria.

---

## Archetype 4: Retrospective / Progress Sync / Quarterly Review
- **Goal**: Align expectations honestly, separate signal from noise, and focus next-cycle execution.
- **Stack**: `Pyramid/MECE + Direct Status Anchor + Variance & Attribution + PREP`
- **Psychology**: Peak-End Rule, Controllable Attribution (builds trust rather than excuses).
- **Heading Track**: Action Headlines.

### Blueprint
1. **`[Opening/Anchor]` "[Cycle] Landed [Green/Amber/Red]: [Core Outcome Verdict]"**: Target vs Actual scorecard at a glance + 1-sentence overall verdict within the First-Screen budget.
2. **`[Attribution]` "[Controllable Gap] Drove [X%] of Slippage; [External Factor] Added [Y%]"**: Separate internal execution/design misses from external shocks—never hide controllable misses behind external noise.
3. **`[Evidence Peak]` "[Tactic 1 & 2] Delivered [Verified Gain] and Should Become Standard"**: 2–3 concrete practices backed by data worth standardizing.
4. **`[End/Ask]` "Next Cycle Focuses on [Max 3 Bets], Pauses [Scope], and Needs [Escalation]"**: Explicit paused/out-of-scope work, top 3 priorities with owners/dates, and specific blockers needing leadership help.

---

## Archetype 5: Competitive / Deep Technical Teardown & Insight
- **Goal**: Distill deep reverse engineering, competitive research, or system analysis into actionable engineering decisions without drowning readers in raw logs.
- **Stack**: `Optional First Principles + Pyramid/MECE + Counter-Intuitive Hook (Optional) + Layered Dissection → Terse Disposition Matrix → P0/P1/P2 Roadmap + PREP`
- **Psychology**: Anchoring, Information Gap (when overturning myths), Cognitive Load Control, Peak-End Rule.
- **Heading Track**: Concise Topic Heading + 1-Sentence Bold Takeaway Lead.
- **Series Light Mode Note**: In series sequels (e.g., `x02` following `x01`), link and reuse shared baselines/terminology and skip or vary optional opening modules to avoid cookie-cutter fatigue.

### Blueprint
1. **`[Opening/Anchor]` Executive Summary & Reading Guide** — *Takeaway Lead + First-Screen TL;DR* (≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL before `---`): architecture verdict, top takeaways/trade-offs, explicit evidence scope (e.g., static baseline vs dynamic test), and a 3-line role routing guide (Exec / Architect / Ops). Keep glossaries out of screen 1.
2. **`[Optional — Myth-Busters]` Key Corrections to Common Assumptions** *(OPTIONAL — include only when overturning genuine misconceptions or writing a standalone anchor piece; skip or vary in series sequels)* — *Takeaway Lead*: Group 3–6 verified corrections into ≤ 3 buckets using *"Common assumption → Verified finding"* framing.
3. **`[Core Trade-Offs (Optional) & System Overview]` Architectural Trade-Offs & System Overview** *(First-Principles Tensions framing is OPTIONAL — use in standalone anchor pieces; skip or vary in series sequels while keeping a clean system overview)* — *Takeaway Lead*: Frame the core domain trade-offs upfront in plain engineering terms, followed by a readable **6–8 node overview diagram** (put 20+ node call graphs in an appendix or collapsible block where supported).
4. **`[Core Layers]` Subsystem Dissection** — *Takeaway Lead per subsystem*: Structure chapters cleanly around the system layers; expand technical mechanisms here ONCE and push raw offsets, bitmasks, and dumps into compact tables or appendices.
5. **`[Evidence Peak]` Gap-to-Decision Matrix** — *Takeaway Lead + Compact Index Table* (max 4–5 cols, cells ≤ 60–80 CJK / ~40–50 words, hard cap 120 CJK / ~75 words): Pair each blind spot or competitor gap with a **terse pointer** (`gap → P0 / P1 / Time-boxed Experiment / Fallback / Accepted Risk`) so zero gaps are dropped—**never duplicate full roadmap steps inside table cells**.
6. **`[End/Action]` Prioritized Engineering Plan (P0 / P1 / P2)** — *Takeaway Lead + Single Expansion Point*:
   - **P0**: Complete foundational stack to adopt/build (including data-plane prerequisites and environment caveats).
   - **P1**: Verified hardening + clearly isolated exploratory experiments with explicit operational safeguards (deadlock, FP, quota/DB limits). Mark only missing current baselines or unapproved thresholds as `[TBD: verify]`; routine future verification steps stay normal tasks.
   - **P2**: Secondary surfaces and operational governance evolution.
7. **`[Honesty Boundary]` Artifact Identity & Open Verification Boundaries** — Compact identity table (versions/hashes) + numbered `#1..#N` `UNCONFIRMED` list for unclosed static/external boundaries, maintaining **100% bidirectional parity** with inline body citations (zero orphans).

---

## Archetype 6: Incident RCA & Response
- **Goal**: Align stakeholders immediately on containment, establish an indisputable root-cause chain, attribute failures honestly, and lock verifiable permanent fixes.
- **Stack**: `Pyramid/MECE + CSA Verdict & Containment Hook + Causal Attribution + Tiered Response Plan + PREP`
- **Psychology**: Anchoring, Controllable Attribution (builds trust), Loss Aversion, Peak-End Rule.
- **Heading Track**: Concise Topic Heading + 1-Sentence Bold Takeaway Lead *(use Action Headlines for brief exec memos)*.

### Blueprint
1. **`[Opening/Anchor]` Verdict & Immediate Containment Ask** — *Takeaway Lead + First-Screen TL;DR* (≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL before `---`): what failed, current service/customer status, severity, and exact containment decision or owner needed now.
2. **`[Mechanism & Scope]` Root-Cause Mechanism & Exact Affected Window** — *Takeaway Lead*: Exact start, detection, mitigation, and full-recovery timestamps (with timezone), quantified blast radius (affected users, requests, data/revenue impact; `[TBD: verify]` if current impact figures are still pending), and the underlying technical failure mechanism.
3. **`[Causal Chain]` Trigger Chain & Controllable vs Uncontrollable Attribution** — *Takeaway Lead*: Concise causal sequence from initial trigger to user impact, explicitly separating controllable design, operational, or process failures from external/uncontrollable factors—never hide controllable gaps behind third-party noise.
4. **`[End/Action]` Tiered Response Plan & External Communications** — *Takeaway Lead + Single Source of Truth*:
   - **Containment**: Active mitigation, rollback/kill-switch state, and temporary operational guards.
   - **Permanent Fix**: Root-cause elimination with owners, target dates, and verification checks (routine future tests are normal action items, not `[TBD: verify]`).
   - **Systemic Hardening**: Architectural, alerting, or testing upgrades preventing the entire failure class, with explicit rollout safeguards.
   - **External / Stakeholder Comms**: Customer status updates, partner notifications, SLA/remediation policy, and next update cadence.
5. **`[Forensic Appendix]` Detailed Timeline, Raw Evidence & Open Investigation Registry** — Minute-by-minute chronological log, raw stack traces, metric snapshots, and (if investigation remains open) a numbered `#1..#N` `UNCONFIRMED` registry with 100% bidirectional parity to body citations. Strip local `file:///` paths and internal-only links from external-facing RCAs.
