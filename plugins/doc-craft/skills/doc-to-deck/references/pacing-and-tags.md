# Presentation Pacing, Density Caps, Functional Tags & Renderer Handoff

## 1. Time-Boxed Slide Budgets

Rule of thumb: **~1.2–1.5 minutes per main content slide**, leaving room for discussion and Q&A.

| Session Length | Main Slides | Q&A Buffer | Recommended Arc Density |
| :--- | :--- | :--- | :--- |
| **5 min** (Lightning / Exec Pitch) | **4–6 slides** | 1–2 min | Hook/Verdict → Pain → Solution (3 pts) → Peak Proof → Ask |
| **15 min** (Standard Review) | **10–14 slides** | 3–5 min | Opening Anchor (2) → Context/Options (3) → Core Solution & Peak (4–6) → Risks & Ask (2–3) |
| **30 min** (Deep Proposal / Tech Talk) | **18–24 slides** | 5–10 min | Full SCQA/Sparkline or Golden Circle with 2–3 contrast beats + architecture + validation + rollout |
| **45 min** (Workshop / Keynote) | **25–32 slides** | 10–15 min | Multi-act structure with periodic recap anchors every ~10 minutes |

## 2. On-Slide Density, Table & Copy Discipline

- **On-Slide Text Cap**: **`≤ 35–50 English words`** or **`≤ 60–80 CJK chars`** per main slide (or 1 focal visual + ≤ 3 short bullets). Move nuance, caveats, and transitions into **Speaker Notes**.
- **Slide Table Limit**: **`≤ 4 columns`** (and ≤ 3–4 rows) with terse cell labels only (`≤ 8–12 words` / `≤ 15–20 CJK chars` per cell). Never drop prose-stuffed document tables onto main slides—move wide matrices or raw specs to `[Appendix]` slides.
- **Anti-Scaffold-Leakage**: Keep slide titles, column headers, and bullets in crisp audience/domain language. Strip internal methodology terms (`First Principles`, `Cost of Inaction`, `irreducible tensions`, `1:1 parity`, `Stop-Doing`, `MECE`, `PREP`) before putting text on screen.

## 3. Functional Slide Tags

Tag every slide with its primary functional job so layout and visual hierarchy stay varied instead of repeating wall-of-bullets slides:

| Tag | Role | Recommended Visual Pattern |
| :--- | :--- | :--- |
| `[Hook]` | Capture attention / set anchor | Big statement, counter-intuitive number, or SCQA 1-liner |
| `[Contrast]` | Amplify value via *What is* vs *What could be* | Split 2-column before/after comparison |
| `[Metric]` | Ground urgency or progress in hard numbers | 1–3 oversized KPI cards + baseline delta |
| `[Compare]` | Evaluate alternatives honestly | Compact `≤ 4-col` × 3–4 row decision matrix with terse cell labels |
| `[Architecture]` | Explain *How* it works | High-level system diagram (`≤ 6–8 nodes`) |
| `[Timeline]` | Show rollout / milestones | Horizontal 3–4 phase roadmap with owners & dates |
| `[Peak]` | Memorable proof climax (Peak-End Rule) | Benchmark chart, pilot win, or live demo cue |
| `[Risk]` | Preempt objections | Compact 3-row × 3-col table (`Risk \| Impact \| Concrete Fallback`) |
| `[Ask]` | Close with unambiguous action | Decision checklist (`Who \| Approves What \| By When`) |
| `[Appendix]` | Backup evidence for Q&A | Detailed tables, schemas, methodology notes |

## 4. Clean Handoff to `slidev-sketch`

When passing an approved `doc-to-deck` script into `slidev-sketch-deck` / `slidev`:
- Map each `### Slide <N>` to a `---` slide separator.
- Use the **Action Title** as the slide `#` / `##` heading.
- Keep **On-Slide Content** within the `≤ 35–50 EN words` / `≤ 60–80 CJK chars` cap and convert **Visual / Layout Hint** into Slidev layouts (`two-cols`, `center`, Mermaid diagrams, or KPI callouts).
- Place **Speaker Notes** inside Slidev HTML comments (`<!-- speaker notes -->`) at the bottom of each slide.
- Separate `[Appendix]` slides after a clear `Appendix` divider slide.
