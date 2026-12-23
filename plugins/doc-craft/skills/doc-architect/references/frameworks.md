# Layered Frameworks, Density Budgets & Psychology Reference

## 1. The Four Orthogonal Layers

| Layer | Question Answered | Frameworks | Selection Mode |
| :--- | :--- | :--- | :--- |
| **1. Thinking Engine** | How do we derive non-obvious truth? | **First Principles** | Optional (redesigns, breakthroughs, challenging conventions) |
| **2. Logical Base** | Is reasoning airtight and non-redundant? | **Pyramid Principle** + **MECE** + **Single Source of Truth** | Always on (except raw chronological appendices/runbooks) |
| **3. Opening + Macro Arc** | How does the audience experience momentum? | **Opening**: SCQA / CSA / Loss Hook<br>**Arc**: Monroe / Golden Circle / Sparkline / Variance-Attribution / Teardown / Incident RCA | Scene-selected by audience & goal |
| **4. Micro Expression** | Is every unit scannable, grounded, and natural? | **Rule of Three** + **PREP** + Density Budgets + Evidence Tags + Anti-Scaffold-Leakage | Always on |

## 2. Core Framework Mechanics

### First Principles (Thinking Engine)
- **Method**: Identify current assumptions → decompose to irreducible constraints (cost, latency, physics, headcount, compliance) → reconstruct the simplest optimal solution from the ground up.
- **Anti-pattern**: Printing "First Principles" as a buzzword while merely copying competitor features.

### Pyramid Principle, MECE & Single Source of Truth (Logical Base)
- **Rules**:
  1. Conclusion first (governing thought at the top).
  2. Top-down summarization (each parent summarizes the children directly below it).
  3. **MECE** (Mutually Exclusive, Collectively Exhaustive) grouping at every level.
  4. Explicit logical order (deductive, structural/spatial, chronological, or rank-by-importance).
  5. **Single Source of Truth (No-Repeat Rule)**: Each layer has one strict job—TL;DR states verdict & Ask; overview/disposition matrices give terse pointers (`gap → decision/tier`); deep dissection and P0/P1/P2 roadmaps are the ONE place mechanisms and steps expand. Never duplicate full prescriptions in both a matrix and the roadmap.
- **When NOT to force Pyramid**: Step-by-step SOPs/runbooks and minute-by-minute incident timelines where chronology *is* the primary value—keep a compact TL;DR at the top and place raw chronological logs in the Forensic Appendix.

### SCQA & Variants (Opening Hook)
- **SCQA**: Situation (agreed baseline) → Complication (what broke/changed) → Question (implicit dilemma) → Answer (your core recommendation).
- **CSA (Executive Express / Active Incidents)**: Verdict/Ask first → Situation & Complication (use when leadership or incident responders need the answer in 10 seconds).
- **SCA (Confidence Build)**: Situation → Complication → Answer (omit explicit Question when obvious).

### Golden Circle (Macro Arc: Strategy & Tech Reviews)
- **Flow**: `Why` (business goal, user impact, constraints) → `How` (differentiated mechanism, trade-off comparison, architecture) → `What` (deliverables, milestones, metrics).
- **Why it beats What-first**: Leading with `What` reduces a proposal to a feature checklist and invites bikeshedding before goals are agreed.

### Sparkline (Macro Arc: Change & Breakthroughs)
- **Flow**: Establish *What is* (painful reality) → contrast with *What could be* (compelling future) → oscillate through key gaps and solutions → resolve at *New Bliss* (sustained post-change state) + clear Call to Action.
- **Best for**: Org transformation, platform migrations, quarterly/annual narrative reviews.

### Monroe's Motivated Sequence (Macro Arc: Funding & Approvals)
- **Flow**: `Attention` (hook/headline) → `Need` (quantified pain & urgency) → `Satisfaction` (concrete solution) → `Visualization` (tangible before/after impact) → `Action` (exact approval, budget, owner, date).

### Causal Attribution & Tiered Response (Macro Arc: Retros & Incident RCAs)
- **Flow**: Verdict & immediate status/containment → exact window & mechanism → causal chain separating **controllable** internal failures from **uncontrollable** external triggers → tiered actions (Containment / Permanent Fix / Systemic Hardening + External Comms) → Forensic Appendix.
- **Why it works**: Owning controllable root causes immediately builds credibility and focuses engineering work on levers the team actually controls.

### Rule of Three & PREP (Micro Expression)
- **Rule of Three**: 3 pillars feel complete yet effortless to remember; 5+ feels like an unsorted dump.
- **PREP**: **P**oint (claim) → **R**eason (logic) → **E**xample (number, benchmark, real case) → **P**oint (takeaway / decision tie-back).

## 3. Five Cognitive & Social Psychology Levers

1. **Cognitive Load Theory (Miller's Law, 4±1 chunks)**: Hiding the conclusion forces readers to hold raw fragments in working memory while guessing your point. Leading with the answer + 3 MECE buckets builds mental folders up front.
2. **Information Gap & Zeigarnik Effect**: Opening with a sharp Complication or counter-intuitive metric creates an unresolved cognitive gap that pulls attention forward far better than bland "project background".
3. **Loss Aversion**: Quantifying ongoing loss ("doing nothing burns $X/month or adds Y hours of on-call toil") motivates decisions roughly 2× harder than abstract future gains.
4. **Narrative Transportation & Contrast Effect**: Pure fact lists trigger critical nitpicking; alternating *What is* vs *What could be* lowers defensiveness and amplifies perceived value through contrast.
5. **Anchoring & Peak-End Rule**: Your opening verdict sets the cognitive anchor that frames all later evidence; after the session, people remember the single sharpest **Evidence Peak** and the **Final Ask**, not the average of every paragraph.

## 4. Quantitative Scannability Budgets & Anti-Scaffold-Leakage

### Quantitative Budgets
- **First-Screen Budget**: **≤ 400–450 CJK chars / ≤ 250–300 English words TOTAL** before the first `---` (including TL;DR, Ask, scope note, and 3-line role guide). Never place glossaries or terminology dumps on screen 1—define terms briefly inline on first mention or move them to an appendix.
- **Table Density Budget**: **Max 4–5 columns**; **target ≤ 60–80 CJK chars (~40–50 English words)** per cell, **hard cap 120 CJK chars (~75 words)**. If content exceeds the cap, convert the table into a compact index table (key/status/tier pointer) + structured subsections.
- **Bold Restraint**: Target **≤ 3–4 bold spans per 1,000 CJK chars (~1–2 anchors per paragraph)** to avoid bold fatigue.
- **Evidence Tags**: `[TBD: verify]` **ONLY** for missing current facts, baselines, or unapproved thresholds (never routine future acceptance steps); `UNCONFIRMED` **ONLY** for unclosed static/external research boundaries with 100% bidirectional `#1..#N` registry parity.

### Anti-Scaffold-Leakage (Dismantle the Scaffolding)
Methodology names are **internal thinking scaffolds**—never leave them exposed in published prose or headings. Translate framework labels and awkward English-to-Chinese calques into natural domain language:

| Internal Scaffold / Calque (Keep Out of Final Prose) | Natural Domain Replacement |
| :--- | :--- |
| `irreducible tensions` / `"三个不可约张力"` | `core architectural trade-offs` / `"三个核心工程权衡"` |
| `Cost of Inaction` / `"不作为代价（Cost of Inaction）"` | `monthly cost of staying on the current stack` / `"维持现状的持续损耗与风险"` |
| `1:1 parity` / `"1:1 映射闭环"` | `disposition for each gap` / `"逐项处置结论"` |
| `Stop-Doing` / `"明确不做清单（Stop-Doing）"` | `out of scope this quarter` / `"本期范围外 / 暂缓项"` |
| `PoC Spike` / `guardrails` (overused as buzzwords) | `time-boxed prototype` / `rollback & alert limits` / `"小范围验证实验"` / `"熔断与回滚约束"` |
| `First Principles` / `MECE` / `PREP` | Drop the label; let the reasoning and clean grouping speak for themselves |
