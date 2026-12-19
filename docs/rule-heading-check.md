# S02 numbered heading check

**No missing or duplicate body case found among the 15 differences.** The [local index](../data/rules/index.json) at `6a8ff66` has 1,737 distinct rule IDs. The [pinned comparison file](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/data/spi-cases.json) has 1,736 distinct IDs. They share 1,729. The outside file has empty labels and no page numbers. It can flag identifiers only.

On 2026-12-19 the heading reviewer compared the 1,765 indexed number markers with [original PDF](../source/CampaignNorthAfrica.pdf) crops on 81 pages, using the [registered DjVu coordinates](../data/external/sources.json) to locate them. The other nine pages were inspected separately. This assisted check covers numbers and selected headings. It cannot exclude omissions shared by the indexes and OCR or certify prose, diagrams, chart values or interpretations. [S02](backlog.md) remains open.

## Differences from the body index

| IDs | Scan finding and disposition |
|---|---|
| External only · 3.61, 3.62, 14.15, 14.27, 23.15, 24.79 | [P. 45](../source/CampaignNorthAfrica.pdf#page=45) prints these as at-press entries, two per column. Keep all six under `addendum`. The left column also adds the parent 3.6, absent from both body lists. |
| External only · 36.56 and local only · 30.56 | The [upstream transcription](https://github.com/tonicebrian/TheCampaignForNorthAfrica/blob/75a037f27346a7cd920a765a2f3cae965b1e07a3/sections/section-30.adoc#L252-L253) labels the port transfer paragraph 36.56. [P. 42 right](../source/CampaignNorthAfrica.pdf#page=42) prints 30.56 between 30.55 and 30.57. [P. 54 left](../source/CampaignNorthAfrica.pdf#page=54) proceeds from 36.5 to 37.0. Keep 30.56 once. |
| Local only · 2.1–2.4, 23.11, 30.6, 56.24 | [P. 4](../source/CampaignNorthAfrica.pdf#page=4) prints four separate headings across three columns. [P. 35 right](../source/CampaignNorthAfrica.pdf#page=35) starts 23.11 below 23.1. [P. 42 right](../source/CampaignNorthAfrica.pdf#page=42) prints 30.6 as a heading alone before 31.0. [P. 75 right](../source/CampaignNorthAfrica.pdf#page=75) separates 56.24 from the tonnage entry 56.23 and allocation entry 56.25. Keep all seven. |

## Contents, repeated numbers and splits

- The [first contents](../source/CampaignNorthAfrica.pdf#page=2) has 193 numbered rows and the [second](../source/CampaignNorthAfrica.pdf#page=48) has 192. In order these match 65 sections and 320 primary cases. All 1,352 secondary body cases have a primary parent. The [p. 1](../source/CampaignNorthAfrica.pdf#page=1) example 6.53 explains numbering. Pages 46, 47, 73 and 90 contain counter corrections, credits, locations and closing matter respectively.
- Of 21 numbered addenda, 14 reuse body IDs. Of seven charts, four reuse body IDs (8.37, 8.89, 37.4, 56.26). Keep separate anchors, especially the [p. 71 road table](../source/CampaignNorthAfrica.pdf#page=71) and [p. 75 convoy paragraph](../source/CampaignNorthAfrica.pdf#page=75) both labeled 56.26. Chart-only IDs are 36.53 on p. 71 and 37.42 and 56.18 on [p. 72](../source/CampaignNorthAfrica.pdf#page=72). The two air distance panels on p. 71 share one 37.4 heading. Likewise [p. 59 left](../source/CampaignNorthAfrica.pdf#page=59) prints parts A and B under one 41.39.
- [P. 65 middle](../source/CampaignNorthAfrica.pdf#page=65) prints 42.7, 42.8, 42.81 and 42.82 after 47.65. Preserve `printed_number` beside 47.7, 47.8, 47.81 and 47.82. [P. 49 left](../source/CampaignNorthAfrica.pdf#page=49) lists the two primary cases under 47. The left columns of pp. 2 and 65 show colon-like marks in 3:1 and 47:4. On [p. 38 left](../source/CampaignNorthAfrica.pdf#page=38) a short stroke above the decimal in 25.12 resembles a colon ([OCR line 17](../data/ocr/038.txt#L17)). Its origin is uncertain. Keep the normalized ID.
- Matching IDs can hide title differences. The [supplement](../data/rule-corrections/supplements/050-065.json) preserves “TABLES” from the 41.5 heading on p. 59. The [split text](../data/rules/logistics-continued.txt#L31) now includes “Supplies” from 54.3 on [p. 74](../source/CampaignNorthAfrica.pdf#page=74). The [six restored body titles](rule-inventory.md#current-signals) leave all numbers unchanged. See [page notes](../data/rule-corrections/notes/) and [continuations](rulebook.md#page-continuations) for the remaining checks.

## Repeat the ID comparison

Run from the repository root with the pinned file downloaded outside the checkout.

```sh
.venv/bin/python -m campaign.rule_inventory --check
.venv/bin/python - /tmp/spi-cases.json <<'PY'
from collections import Counter
import hashlib, json, pathlib, sys
raw = pathlib.Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == '52c46c3a9a3861cbe10b4fe5d8229488114c8acf26349c8604821b92b4c0b701'
external = Counter(x['id'] for x in json.loads(raw)['cases'])
rows = json.loads(pathlib.Path('data/rules/index.json').read_text())
body = Counter(r['number'] for r in rows if r['kind'] == 'rule')
assert max(body.values()) == max(external.values()) == 1
print(len(body & external), sorted(external - body), sorted(body - external))
spans = map(json.loads, pathlib.Path('data/rule-inventory/spans.jsonl').read_text().splitlines())
assert [s['number'] for s in spans if s['kind'] == 'contents'] == [
    n for n in body if len(n.split('.')[1]) == 1]
PY
```
