# Methodology Reference: Dual-Tree Three-Sheet Technical Design

This reference captures the structural invariants behind `tech-req-design`. Treat these schemas as domain-adaptable templates rather than rigid bureaucracy.

## 1. Three-Sheet Architecture Overview

| Sheet | Role | Primary Audience Question Answered |
| :--- | :--- | :--- |
| **Sheet 1: 命题与预期策略** | Scope lock & design constraints | "What exact problem are we solving, what tier are we focusing on, and what boundaries cannot be violated?" |
| **Sheet 2: 场景与检测/解决思路拆解** | Pure subject-side scenario tree (3 levels max) | "What are all the MECE paths the subject must or frequently takes, where is the real evidence, what is cheap vs unsolvable, and what breaks production?" |
| **Sheet 3: 核心特征推导与逻辑单元设计** | Single-table horizontal derivation + unit summary card | "What cross-stage invariants emerge from Sheet 2, which cohesive logical units naturally follow, what constraints govern each unit, and what is the phasing?" |

---

## 2. Sheet 1 Schema (`命题与预期策略`, 3 Columns)

| Column | Name | Content Rules |
| :--- | :--- | :--- |
| A | `模块` | 4 vertically merged blocks: `命题 / 标题`, `定位`, `业务背景`, `预期策略（设计约束）`. |
| B | `细分项` | Concise numbered sub-items (3 items under `定位`, 3–4 under `业务背景`, 3–5 under `预期策略`). |
| C | `核心定义与设计约束` | Each item 1–3 crisp sentences. Explicitly declare: (a) closed-loop boundary (what external dependencies are excluded); (b) capability shift (`from X to Y`); (c) target tier focus; (d) graduated response / stability bottom line (separating zero-tolerance baseline actions from risk-gated dynamic actions if applicable). |

---

## 3. Sheet 2 Schema (`场景与检测/解决思路拆解`, 11 Columns)

### Dual-Tree Rule
- **Subject Tree (`Sheet 2`)**: Models *only* the subject's activity chain (`When → Do What → How To`).
- **Solution Tree (`Sheet 3`)**: Models *only* the system's logical architecture, state transitions, and containment/response units.
- Never insert a "System Defense / Containment" stage as a sibling to attacker/business stages inside `Sheet 2`.

### Standard 11-Column Layout

> **Domain adaptation**: The column labels below use security/detection phrasing where helpful; for general engineering topics (e.g., distributed systems, data pipelines, agent runtimes), map `案例举证` → `典型实测/故障案例`, `检测/解决思路` → `实现/解决思路`, `副作用/误报挑战` → `副作用/稳定性风险`, and `对方案/遏制层的输入诉求` → `对架构层的输入诉求`.

| Col | Header | Guidance |
| :--- | :--- | :--- |
| A | `核心对象` | Single vertically merged subject definition (including target scope tier). |
| B | `一级场景 - When` | Lifecycle stage name + 1-line `意图：...` (3–4 stages, merged across children). |
| C | `二级场景 - Do What` | MECE goal name + 1-line `意图：...` (2–4 per L1; **never leak How To**). |
| D | `三级场景 - How To` | Action name + second-line tag: `【强必经】` (true invariant only) or `【高发动作】`. |
| E | `案例举证（课题特化）` | Optional case-specific column placed immediately after `How To`. Tag sources (`【一手实案】`, `【行业公开事件备注】`, `【框架审计 & 沙盒实测】`). Include sanitized command/log snippets; write `无` if no firsthand case exists. |
| F | `检测 / 解决思路` | First line: `【检测/实现难度：<级> / <性价比或定位>】`. Body: **plain-language logic**. Final parenthetical line: brief reuse & difficulty note against existing telemetry/infrastructure. |
| G | `关键子问题` | Numbered list (`1. 2. 3.`) of concrete failure modes, evasion bypasses, or operational bottlenecks. |
| H | `子技术思路` | Numbered list (`1. <短标题>：...`) of counter-mechanisms, noise-reduction patterns, and verified competitor/industry learnings. |
| I | `副作用 / 误报挑战` | Explicit production blast-radius warnings (`严禁` / `绝不可` / `切忌`) and asset-role conflicts. |
| J | `业务特征总结提炼` | High-robustness underlying behavior invariant explaining *why* this pattern persists. |
| K | `对方案/遏制层的输入诉求` | Concrete signal weight, response tier mapping (e.g., `【常态零容忍底线】`, `【灰度狩猎级】`, `【一级/二级/三级遏制】`), or hard architectural constraint passed to `Sheet 3`. |

---

## 4. Sheet 3 Schema (`核心特征推导与逻辑单元设计`, 6 Columns + Summary Card)

### Part 1: Single-Table Horizontal Derivation (`A:F`)

Why one horizontal table instead of two stacked tables?
- Stacked tables sever traceability between business characteristics and system modules.
- A single horizontal table lets each characteristic's architectural requirements (`Col D`, 1 requirement per sub-row) immediately derive a logical unit (`Col E`) and its constraints (`Col F`).

| Badge in `Col E` | Meaning | When to Use |
| :--- | :--- | :--- |
| `【首建】` | First introduction of a core logical unit | When a requirement establishes a new cohesive responsibility boundary. |
| `【打补丁】` | Capability patch on an existing unit | When a later characteristic adds an input feed, dynamic state, or closing output to an already-created unit. |
| `【加约束】` | Behavioral or scheduling guardrail added to an existing unit | When a later characteristic tightens *how* an existing unit decides, triggers, or switches modes. |
| `【进阶扩展】` | Mid/long-term optional extension module or major evolution | When an enhancement brings significant precision or performance upside (e.g., traffic-layer attribution, baseline filtering) without blocking Phase 1 MVP. |

### Column F Discipline (High-Level Qualitative Constraints)
- Move the *"why / intent"* into `Col D`.
- Delete redundant `"解决：xxx"` preambles.
- Delete premature quantitative specs (`50ms`, `30 slots`, `80%+`, `≥3 hops`) unless explicitly approved as a top-level SLA in `Sheet 1`.
- Keep `Col F` to **1–3 crisp numbered qualitative statements** covering only hard functional requirements and non-negotiable safety/performance constraints.

### Part 2: Compact Unit Summary Card (`1 Row per Logical Unit`)

Placed beneath a blank spacer row on the same `Sheet 3`, aligned cleanly to the 6-column grid (`A:B` merged for unit name, `C` for inherited characteristics, `D:E` merged for consolidated responsibility boundary, `F` for delivery phasing):
- **`本期` / `本期核心` / `本期必做`**: Phase 1 pragmatic MVP scope.
- **`预研` / `长期/预研` / `进阶预研`**: Items requiring prototype validation, kernel/driver review, or mid-term roadmap alignment.

---

## 5. External Input / Supplement Triage (3-Tier Filter)

When integrating competitor audits, secondary case collections, or peer review spreadsheets mid-way through a design, never copy-paste wholesale. Always classify findings into three tiers for user sign-off:

1. **Tier 1 — Must-Add True Blind Spots & Assumption Corrections**: Real firsthand bypasses that break an existing assumption, missing critical stages, or major production false-positive red lines. Integrate directly into `Sheet 2` (and sync boundary impacts to `Sheet 1`/`Sheet 3`).
2. **Tier 2 — Optional Lightweight Strengtheners**: Low-cost 1-line additions leveraging already-built internal capabilities, or edge cases better folded into existing rows as notes rather than inflated into new Level 3 rows.
3. **Tier 3 — Defer to Detailed Design**: Code-level repo gap tables, raw regex/IOC lists, exact sliding-window constants, and implementation effort estimates. Keep in external reference notes so the high-level design workbook stays scannable.
