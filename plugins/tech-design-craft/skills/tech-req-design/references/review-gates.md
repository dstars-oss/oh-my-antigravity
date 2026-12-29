# Review Gates: Stage-by-Stage Self-Audit Checklist

Run the matching gate before asking the user to approve a stage or before exporting the final workbook.

## Gate 0: Proposition & Constraints (`Sheet 1`)
- [ ] **Clear boundary**: Explicitly states what is *in scope* and what external dependencies are *not required* (e.g., single-host closed loop).
- [ ] **Sharp capability shift**: Expresses the upgrade as `from <old granularity> to <new granularity>`, without distorting real attacker/domain physics.
- [ ] **Tiered focus**: If the problem space splits into obvious difficulty tiers, explicitly locks which tier this design targets first.
- [ ] **Compact constraints**: Every constraint is 1–3 sentences; zero walls of prose.
- [ ] **Baseline vs Dynamic separation**: If immediate zero-tolerance actions coexist with risk-gated dynamic actions, the boundary between them is stated cleanly.

## Gate 1: Scenario Skeleton (`Sheet 2` Levels 1–2)
- [ ] **Dual-tree clean**: Zero defender/system modules disguised as parallel stages in `Sheet 2`.
- [ ] **Depth capped**: Maximum 3 levels (`When → Do What → How To`) unless user requested deeper breakdown.
- [ ] **MECE Level 2**: Sibling Level 2 buckets neither overlap nor miss major terminal goals (e.g., business integrity abuse alongside exfiltration and destruction).
- [ ] **No How-To leakage**: Level 2 names express *goals*, not a single tool or technique.

## Gate 2: Level 3 Dissection (`Sheet 2` Full Rows)
- [ ] **Honest evidence**: Zero fabricated commands or logs; missing firsthand evidence is explicitly written as `无`; source tiers (`一手实案` vs `公开备注` vs `审计/沙盒实测`) are never blurred; secrets/IPs are redacted (`<REDACTED>`, `<C2_IP>`).
- [ ] **Honest difficulty & ROI**: High-difficulty or single-point unsolvable scenarios are openly labeled and redirected upstream rather than patched with wishful rules.
- [ ] **Restrained `【强必经】`**: Only true physical/protocol invariants carry `【强必经】`; bypassable habits use `【高发动作】`.
- [ ] **Plain-language ideas**: Core detection/solution prose is free of raw hex codes, internal enum dumps, or obscure telemetry jargon (底层遥测仅在末行括号简评复用性与难度).
- [ ] **False-positive red lines checked**: High-blast-radius production assets (databases, build servers, hot-deploy pipelines, startup windows) have explicit guardrails.

## Gate 3: Characteristic-to-Unit Derivation (`Sheet 3`)
- [ ] **Traceable characteristics**: Every cross-stage business characteristic cites concrete `Sheet 2` scenario IDs.
- [ ] **One horizontal table**: Characteristics, architectural requirements, derived logical units, and constraints flow left-to-right on aligned rows with vertical merges on the left.
- [ ] **No redundant entities**: Overlapping concerns patch (`【打补丁】`) or constrain (`【加约束】`) existing units instead of spawning weak new boxes.
- [ ] **Qualitative & concise `Col F`**: Zero `"解决 xxx"` repetition, zero premature numeric implementation constants, strictly 1–3 crisp numbered items per cell, with intent placed in `Col D`.
- [ ] **Summary card synced**: Every `【首建】`/`【打补丁】`/`【加约束】`/`【进阶扩展】` row in Part 1 is accounted for in the bottom 1-row-per-unit summary card.
- [ ] **Reverse coverage check**: Every high-priority signal, unsolvable terminal scenario, and production red line from `Sheet 2` is demonstrably closed by at least one unit in `Sheet 3`.
- [ ] **Cross-sheet consistency**: Scenario counts, response tier names, and red lines match 100% across `Sheet 1`, `Sheet 2`, and `Sheet 3`.
