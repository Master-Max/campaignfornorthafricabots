# Game records

Find one printed item with the [task router](../docs/index.md). The modules here read addresses, piece identities and form entries, and export provisional records for inspection. Run them from the repository root through `campaign.*`. No record grants a legal action.

| Question | Starting point | Check before using a value |
|---|---|---|
| How does a turn unfold? | [Compare §§5, 33 and 48](sequence.md) | Module choice, phase letters, repeated stages, player roles, secret decisions and unresolved timing |
| Which case or chart? | [Rulebook](rules.md) · [chart catalog](../docs/charts.md) | [Evidence status](../docs/evidence.md), continuations, printed addenda, later correction leads |
| Which cell or side? | [Map conventions](map.md) · [hex records](../data/semantic/hexes.jsonl) | Printed addresses, seam aliases, both endpoints, separate Malta grid and [excluded observations](../data/features/coverage.json) |
| Which physical piece? | [Counter records](../data/semantic/counters.jsonl) · [face guide](../visualization/counters.md) | Sheet, row, column, reverse, monochrome guide, corrections and organization charts |
| Which paper field? | [Field meanings and sources](logs.md) · [catalog](../data/logs/forms.json) · [entry examples](../visualization/logs.md) | Printed labels, quantities, timing and disputes. Field permissions and precedence remain open. |

Keep IDs as strings, including case-sensitive suffixes and leading zeros. Preserve a missing reverse separately from a supplied blank face. An empty feature search leaves the mark unknown. For revisions start with the [input and rebuild guide](../ingestion/README.md) and [review procedure](../docs/review-assignments.md).
