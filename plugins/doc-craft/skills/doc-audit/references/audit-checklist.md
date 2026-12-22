# Document Audit Rubric & Rewrite Patterns

## 1. Buried-Lede Test

**Symptom**: The first 2–4 paragraphs explain history, methodology, or team effort, and the actual recommendation appears in Section 4 or the last paragraph.

| Pattern | Weak (Chronological / Discovery Order) | Strong (Decision-First / CSA or SCQA) |
| :--- | :--- | :--- |
| **Opening** | "Over the last 6 weeks we investigated checkout latency across 4 services..." | "We recommend migrating session cache to Redis Cluster by Q2 to cut p99 checkout latency by 45% (saving ~$18k/mo in timeout retries). Decision needed by Friday." |

## 2. MECE & Abstraction Audit

Check every group of sibling headings or bullets against four failure modes:
- **Overlap**: Two bullets describe the same cause from different angles (e.g., "Slow queries" and "Missing DB indexes"). Merge or subordinate one under the other.
- **Gap**: Obvious stakeholder question missing (e.g., benefits listed with zero mention of cost, migration risk, or rollback).
- **Mixed Level**: Putting a strategic goal ("Improve reliability") beside a tactical task ("Bump retry timeout to 3s").
- **Chunk Overload**: 6–10 flat bullets under one heading. Re-cluster into **3 themed pillars**.

## 3. So-What & Evidence Pass

Run two passes on every claim:
1. **Outcome test ("So what?")**: Rewrite activity statements ("Refactored the ingestion pipeline") into impact statements ("Cut data freshness lag from 4h to 12m, unblocking same-day finance close").
2. **Traceability test**: Every metric, cost, timeline, or comparison must have a source in the draft. If missing, never hallucinate—insert `[TBD: verify — e.g., baseline p99 latency]`.

## 4. De-Jargon Translation Checklist

When writing for executives, PMs, or partner teams:
- Replace internal codenames and acronyms on first mention (or drop them if irrelevant to the decision).
- Translate technical metrics into user/business consequences:
  - *p99 latency 1.8s → 240ms* ⇒ "Cuts slow checkout abandonment by ~X% [TBD: verify]".
  - *40% CPU reduction* ⇒ "Delays next cluster scale-up by 2 quarters (~$Y saved)".
- Move schemas, SQL snippets, raw binary offsets, hex bitmask dumps, and 20+ node diagrams into **collapsible callouts or an Appendix**; keep main-body narrative focused on mechanisms and pair it with a crisp 6–8 node overview diagram.
- Check for **acronym collisions** (e.g., using `ML` for both *Machine Learning* and *MonitorLevel*) and **TL;DR bloat** (cap first-screen summaries at ≤ 300–400 words / ≤ 3 chunks).
- Audit recommendations for **diagnosis-to-prescription parity** and **side-effect guardrails**: never fabricate acceptance numbers (`<3%`, `500 ms`) without benchmarks—mark them `[TBD: verify]` and separate proven designs from PoC Spikes.

## 5. Action-First Email / Slack Template

```markdown
**Subject**: [Decision Needed by <Date>] <Core Recommendation in ≤12 words>

**TL;DR / Ask**: <1 sentence on what you need approved or aligned on>.

**Why now**: <1–2 sentences quantifying the current cost/risk or opportunity>.

**3 Key Reasons**:
1. **<Pillar 1>**: <Claim + concrete evidence>.
2. **<Pillar 2>**: <Claim + concrete evidence>.
3. **<Pillar 3>**: <Claim + concrete evidence>.

**Key Risk & Mitigation**: <Top objection + concrete guardrail>.

**Next Step**: Reply "Approved" (or flag concerns) by <Date/Time>; full doc linked below.
```
