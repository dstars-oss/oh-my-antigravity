# Document Audit Rubric & Rewrite Patterns

## 1. Buried-Lede & First-Screen Budget

**Symptoms**:
- First 2–4 paragraphs recite history, effort, or methodology while the recommendation sits in Section 4.
- Opening block before the first `---` bloats past **`400–450 CJK chars`** or **`250–300 English words`** (counting TL;DR, Ask, scope note, and 3-line role guide together).
- A glossary or terminology table sits on screen 1—**evict it** (define briefly inline on first mention or move to an appendix).

| Pattern | Weak (Chronological / Bloated Screen 1) | Strong (Decision-First & Within Budget) |
| :--- | :--- | :--- |
| **Opening** | "Over the last 6 weeks we investigated checkout latency across 4 services..." (+ 200-word glossary table) | "We recommend migrating session cache to Redis Cluster by Q2 to cut p99 checkout latency by 45% (saving ~$18k/mo in timeout retries). Decision needed by Friday." |

## 2. MECE, Cross-Section Deduplication & Single Source of Truth

Check every group of sibling headings or bullets against four MECE failure modes:
- **Overlap**: Two bullets describe the same cause from different angles (e.g., "Slow queries" and "Missing DB indexes"). Merge or subordinate.
- **Gap**: Obvious stakeholder question missing (e.g., benefits listed with zero mention of cost, migration risk, or rollback).
- **Mixed Level**: Putting a strategic goal ("Improve reliability") beside a tactical task ("Bump retry timeout to 3s").
- **Chunk Overload**: 6–10 flat bullets under one heading. Re-cluster into **≤ 3 themed pillars**.

Enforce **Single Source of Truth (No-Repeat Rule)**:
- **Flag 3+ repeats**: Any finding, caveat, or recommendation repeated 3+ times across TL;DR, Myth-Busters, Matrices, Dissection, and Roadmap must be cut to one authoritative home.
- **Stop 1:1-matrix vs roadmap duplication**: Never write full prescriptions twice. Assign each layer one strict job:

| Layer | Strict Job | What to Cut |
| :--- | :--- | :--- |
| **TL;DR (Screen 1)** | Verdict & Ask only | Implementation steps, glossaries, long caveats |
| **Overview / Disposition Matrix** | Terse pointer (`gap → decision/tier`) | Multi-sentence fix descriptions duplicated in roadmap |
| **Dissection & P0/P1/P2 Roadmap** | Single expansion point for mechanisms & steps | Re-explaining background already settled above |

Also verify:
- **Diagnosis-to-Prescription Parity**: Every major gap surfaced in analysis maps to a concrete disposition (P0 / P1 / fallback / accepted risk), with foundational prerequisites in P0.
- **Dual-Track Headings**: Short **Action Headlines** for proposals/memos/decks; concise **topic headings + 1-sentence bold Takeaway Lead** for long technical/knowledge-base docs.

## 3. Table Density & Bold Fatigue Rubric

| Metric | Target | Hard Cap (Audit Flag) | Rewrite Pattern |
| :--- | :--- | :--- | :--- |
| **Table columns** | `3–4 cols` | `> 5 cols` (max `4–5`) | Split or demote secondary attributes to subsections |
| **Table cell length** | `≤ 60–80 CJK chars` (`~40–50 EN words`) | `> 120 CJK chars` (`> ~75 EN words`) | Convert to compact index table (`Item \| Status \| Tier`) + structured subsections |
| **Bold density** | `≤ 3–4 spans / 1,000 CJK chars` (`~1–2 anchors / para`) | `> 4 spans / 1,000 CJK chars` | Strip decorative bolding; bold only governing claims or key decision anchors |

## 4. So-What, Evidence Tags & Bidirectional `#N` Parity

Run three checks on claims and citations:
1. **Outcome test ("So what?")**: Rewrite activity statements ("Refactored the ingestion pipeline") into impact statements ("Cut data freshness lag from 4h to 12m, unblocking same-day finance close").
2. **Evidence tag separation**: Never fabricate numbers or thresholds, and never misuse tags:

| Tag | Valid Use | Misuse to Strip / Fix |
| :--- | :--- | :--- |
| `[TBD: verify — <detail>]` | Missing current fact, baseline metric, or unapproved quantitative threshold | Routine future rollout, testing, or standard acceptance tasks (write as normal action items) |
| `UNCONFIRMED` | Unclosed static/external research boundary (e.g., runtime path not dynamically observed) | Internal planning TODOs or known facts |

3. **Bidirectional `#1..#N` Citation Parity**: Build a two-way map between body `#N` citations and the consolidated evidence/`UNCONFIRMED` registry. Flag and fix:
   - **Orphan registry entries**: Listed in registry (`#7`) but never cited in body text.
   - **Dangling body references**: Cited in body text (`#12`) with no matching registry row.

## 5. Anti-Scaffold-Leakage, De-Jargon & Delivery Hygiene

### Anti-Scaffold-Leakage Rewrite Patterns

Internal thinking frameworks (`First Principles`, `Cost of Inaction`, `MECE`, `PREP`, `Stop-Doing`) must be dismantled into natural domain language before delivery:

| Leaked Scaffold / Calque (Flag) | Natural Audience Rewrite |
| :--- | :--- |
| `"三个不可约张力"` / `"irreducible tensions"` | `"三大核心工程约束"` / `"three core architectural constraints"` |
| `"不作为代价（Cost of Inaction）"` | `"维持现状的风险与成本"` / `"cost of keeping the current architecture"` |
| `"1:1 映射闭环"` / `"1:1 parity"` | `"逐项处置方案"` / `"disposition by gap"` |
| `"明确不做清单（Stop-Doing）"` | `"本期范围边界 / 暂不投入项"` / `"explicitly out of scope this quarter"` |
| Overuse of `"护栏 / PoC Spike / Gate"` | Domain terms: `"熔断阈值"`, `"小范围可行性验证"`, `"放量准入条件"` / `"circuit breaker"`, `"feasibility check"`, `"rollout check"` |

### Audience Translation & Forensic Separation
- Replace internal codenames and acronyms on first mention (drop them if irrelevant to the decision), and fix **acronym collisions** (e.g., `ML` meaning both *Machine Learning* and *MonitorLevel*).
- Translate technical metrics into user/business impact:
  - *p99 latency 1.8s → 240ms* ⇒ "Cuts slow checkout abandonment by ~X% `[TBD: verify]`".
  - *40% CPU reduction* ⇒ "Delays next cluster scale-up by 2 quarters (~$Y saved)".
- Move schemas, SQL snippets, raw binary offsets, hex bitmask dumps, and 20+ node diagrams into **collapsible callouts (where supported) or an Appendix**; pair main prose with a clean **6–8 node overview diagram**.

### Delivery Hygiene (By Target Surface)
- **`Standalone External or Cross-Team Deliverable`**:
  - Zero local machine `file:///` paths.
  - Zero personal usernames, home directories, or local-only repo links.
  - Zero unsupported platform-specific syntax (strip Obsidian `> [!callout]` blocks and `[[wikilinks]]` for plain Markdown targets).
- **`Git Repo Markdown`**: Standard GFM and repo-relative links only.
- **`Obsidian Vault`**: Vault-relative wikilinks and callouts permitted; keep topic headings concise so anchor links stay stable.

## 6. Executive Compression & Subtraction Targets

Every audit rewrite should report **concrete cuts/merges** and **net word/character reduction**, not only added caveats:
- **Mode A (Tightened Full Doc)**: Cut repeated sections, merge matrix/roadmap duplicates, evict screen-1 glossaries, and flatten prose tables for net length reduction.
- **Mode B (One-Page Executive Brief)**: Compress to `≤ 400–450 CJK chars` / `≤ 250–300 EN words` above the fold (Verdict + SCQA + 3 Pillars + Risks + Ask).
- **Mode C (Action-First Email / Slack Summary — 150–250 EN words / ~250–350 CJK chars)**:

```markdown
**Subject**: [Decision Needed by <Date>] <Core Recommendation in ≤12 words>

**TL;DR / Ask**: <1 sentence on what you need approved or aligned on>.

**Why now**: <1–2 sentences quantifying the current cost/risk or opportunity>.

**3 Key Reasons**:
1. **<Pillar 1>**: <Claim + concrete evidence>.
2. **<Pillar 2>**: <Claim + concrete evidence>.
3. **<Pillar 3>**: <Claim + concrete evidence>.

**Key Risk & Mitigation**: <Top objection + concrete fallback>.

**Next Step**: Reply "Approved" (or flag concerns) by <Date/Time>; full doc linked below.
```
