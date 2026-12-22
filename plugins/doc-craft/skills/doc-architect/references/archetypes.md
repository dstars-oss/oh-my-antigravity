# Five Core Document & Presentation Archetypes

Use these blueprints as starting scaffolds. Adapt section titles into **action headlines** (complete claims, never generic nouns like "Background" or "Next Steps").

---

## Archetype 1: Executive Decision / Proposal / Budget Ask
- **Goal**: Secure a fast Yes/No, headcount, or budget decision.
- **Stack**: `Pyramid/MECE + CSA or SCQA Opening + Monroe's Motivated Sequence + PREP`
- **Psychology**: Cognitive Load, Anchoring, Loss Aversion, Peak-End.

### Blueprint
1. **`[Opening/Anchor]` Executive Verdict & Exact Ask**: Decision needed, owner, deadline, and 1-sentence recommendation.
2. **`[Tension/Need]` SCQA Context & Cost of Inaction**: Quantified pain/risk if status quo continues (`[TBD: verify]` if unquantified).
3. **`[Core Pillars]` 3 MECE Arguments for the Proposal**: Each pillar structured via PREP (claim + logic + concrete proof).
4. **`[Evidence Peak]` ROI / Visualization & Key Trade-offs**: The single most compelling benchmark, financial model, or before/after comparison.
5. **`[Risk & Mitigation]` Top 3 Risks + Fallbacks**: Preempt predictable objections with concrete guardrails.
6. **`[End/Ask]` Decision & Resource Checklist**: Who signs off on what, exact resources required, and first 30-day milestone.

---

## Archetype 2: Change / Pain-Point Breakthrough / Vision
- **Goal**: Overcome inertia and mobilize buy-in for a major shift or architectural rethink.
- **Stack**: `First Principles + Pyramid/MECE + Cost-of-Inaction Hook + Sparkline Arc + PREP`
- **Psychology**: Zeigarnik Effect, Loss Aversion, Narrative Transportation & Contrast.

### Blueprint
1. **`[Opening/Hook]` Counter-Intuitive Fact or Painful Reality (*What is*)**: Quantified symptom that breaks complacency.
2. **`[Contrast]` Target State (*What could be*)**: Clear, concrete picture of the unlocked state.
3. **`[Thinking Engine]` First-Principles Root Cause**: Strip away surface patches; expose the irreducible bottleneck or broken assumption.
4. **`[Solution Contrast]` Breakthrough Approach (3 Pillars)**: Oscillate current limitation vs new mechanism across 3 MECE shifts.
5. **`[Evidence Peak]` Proof Point / Pilot Result**: Prototype benchmark, small-scale win, or industry precedent proving feasibility.
6. **`[End/New Bliss]` New Normal & Immediate Pilot Ask**: What sustained success looks like + low-regret next step to start now.

---

## Archetype 3: Technical Design / Architecture Review (RFC / Design Doc)
- **Goal**: Build engineering trust, surface trade-offs honestly, and pass design review cleanly.
- **Stack**: `Optional First Principles + Pyramid/MECE + SCQA Opening + Golden Circle (Why→How→What) + PREP`
- **Psychology**: Golden Circle alignment, Authority/Social Proof (benchmarks & constraints).

### Blueprint
1. **`[Opening/Anchor]` TL;DR & Review Ask**: What we are building, why now, and what specific feedback/sign-off is requested.
2. **`[Why]` Business Goals, Non-Goals & Hard Constraints**: Scale, latency, SLO, cost, security, and explicit out-of-scope boundaries.
3. **`[How — Options]` Alternatives Comparison Matrix**: Side-by-side comparison of 2–3 viable options (including "do nothing") against the constraints above, with clear rejection rationales.
4. **`[How — Architecture]` Recommended Design**: Core components, data flow, failure modes, and key invariants (keep deep schemas in Appendix).
5. **`[Evidence Peak]` Validation & Stress-Test Plan**: Load tests, benchmarks, migration safety, rollback path, and observability metrics.
6. **`[What — Rollout]` Phased Milestones & Ownership**: Delivery phases, cross-team dependencies, and launch criteria.

---

## Archetype 4: Retrospective / Progress Sync / Quarterly Review
- **Goal**: Align expectations honestly, separate signal from noise, and focus next-cycle execution.
- **Stack**: `Pyramid/MECE + Direct Status Anchor + Variance & Attribution + PREP`
- **Psychology**: Peak-End Rule, Controllable Attribution (builds trust rather than excuses).

### Blueprint
1. **`[Opening/Anchor]` Headline Outcome (RAG Scorecard)**: Target vs Actual at a glance (`Green` / `Amber` / `Red`), with a 1-sentence overall verdict.
2. **`[Attribution]` Root-Cause Analysis (Controllable vs Uncontrollable)**: Distinguish internal execution/design gaps from external factors—never hide controllable misses behind external noise.
3. **`[Evidence Peak]` Verified Wins & Reusable Playbook**: 2–3 concrete tactics that worked, backed by data, worth standardizing.
4. **`[End/Ask]` Next-Cycle Focus (Max 3 Bets) & Escalations**: Explicit stop-doing list, top 3 priorities with owners/dates, and specific blockers needing leadership help.

---

## Archetype 5: Competitive / Deep Technical Teardown & Insight
- **Goal**: Distill deep reverse engineering, competitive research, or system analysis into actionable engineering decisions without drowning readers in raw logs.
- **Stack**: `First Principles + Pyramid/MECE + Counter-Intuitive Findings Hook + Layered Dissection → P0/P1/P2 Roadmap + PREP`
- **Psychology**: Anchoring, Information Gap (Myth-Busting), Cognitive Load Control, Peak-End Rule.

### Blueprint
1. **`[Opening/Anchor]` Compact TL;DR + Role-Based Reading Guide**: ≤ 300–400 words (architecture verdict + top 3 takeaways to reuse + top 3 pitfalls/trade-offs), explicit document scope (e.g., static baseline vs dynamic benchmark), and a 3-line role routing guide (Exec / Architect / Ops).
2. **`[Counter-Intuitive Hook]` High-Confidence Corrections / Myth-Busters**: Group 3–6 findings into ≤ 3 MECE buckets using self-contained *"Common assumption → Verified finding"* framing.
3. **`[First Principles & Overview]` Core Engineering Tensions + Clean High-Level Diagram**: Frame the irreducible trade-offs upfront, followed by a readable **6–8 node overview diagram** (put 20+ node detailed call graphs in a collapsible callout).
4. **`[Core Layers]` MECE Subsystem Dissection**: Map chapters 1:1 to the core tensions; keep narrative sentences focused on mechanism and push raw offsets, bitmasks, and raw dumps into tables/collapsible blocks/appendices.
5. **`[Evidence Peak]` Adversarial / Capability Matrix with 1:1 Disposition**: Pair every discovered blind spot or competitor gap with an explicit **Self-Dev Disposition** column (P0 / P1 / P1 Spike / Behavior-Engine Fallback / Accepted Residual Risk) so no gap is silently dropped.
6. **`[End/Action]` Rule-of-Three Engineering Roadmap (P0 / P1 / P2)**:
   - **P0**: Complete foundational stack to reuse (including data-plane prerequisites and environment caveats).
   - **P1**: Verified hardening + clearly labeled **PoC Spikes** with explicit side-effect guardrails (never invent unbenchmarked numbers—mark `[TBD: verify]`).
   - **P2**: Secondary surfaces and operational governance evolution.
7. **`[Honesty Boundary]` Artifact Identity Table + Consolidated `UNCONFIRMED` Registry**: Exact versions/hashes plus a numbered `#1..#N` list of unverified runtime boundaries cross-referenced consistently from the body.
