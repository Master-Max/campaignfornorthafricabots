# S02 rule reconciliation queue

This is a machine inventory for [S02](backlog.md). It confers no visual review or acceptance. The [first bounded review](rule-review-01.md) remains a separate reading. Run from the repository root.

```sh
.venv/bin/python -m campaign.rule_inventory --page 59
.venv/bin/python -m campaign.rule_inventory --section 54
.venv/bin/python -m campaign.rule_inventory --check
.venv/bin/python -m unittest tests.test_rule_inventory tests.test_rules
```

Use `--write` to rebuild the three files after an intentional source change. Without arguments the command prints counts. Queries regenerate from local inputs. The command checks OCR digests, page boundaries, unique anchors, index order within each page and numbered TXT targets. The tests also compare the full anchor sequence and check that every nonblank page-content line belongs to exactly one span. They inject dropped prose, duplicates, malformed headings and broken targets. Existing [rule tests](../tests/test_rules.py) check Markdown targets and the outline.

## Assign a small check

Choose a page, then a single case or column. For example, use `.venv/bin/python -m campaign.lookup rule 41.5` and the page 59 query. Give a fresh reader the [scan page](../source/CampaignNorthAfrica.pdf#page=59), case identifier and a unique output path. Ask for printed wording, column, bounds and continuation before sharing the differences. A second reader should compare in both directions, including nearby regions with no signals. Record revision, scope, denominator and disagreements under the [assignment guide](review-assignments.md). Check [later errata](../ingestion/external-sources.md) separately from pp. 45–46.

- [Pages](../data/rule-inventory/pages.jsonl) contains 90 records. `file` identifies `data/rules/<file>.txt`. `lines` counts nonblank content lines excluding the PDF page label. OCR lines count LF breaks in `data/ocr/NNN.txt`, with the form-feed separator occupying one line. Columns count OCR strips starting at 1. A single strip can contain multiple printed columns. These are search hints, especially on p. 48.
- [Spans](../data/rule-inventory/spans.jsonl) covers 6,215 such lines. `text` through `end` is an inclusive TXT range. `ocr` and `column` locate a matched marker. `raw_number` preserves a differing token or reordered match. `printed_number` carries the four index exceptions on p. 65. A `lead` names the preceding rule in `after` as a candidate. For instance, §54.14 crosses from p. 69 to p. 74. Inspect the lead independently before attributing it.
- [Sections](../data/rule-inventory/sections.jsonl) groups the numbered material and associated leads for §§1–65. The section query prints the entire page signal record for context, then only the relevant spans. Unassigned matter such as counter corrections and bibliography is accessible by page.

## Current signals

The [scan correction packets](../data/rule-corrections/) cover PDF pp. 1–90. The [page notes](../data/rule-corrections/notes/) retain heading differences, figure details and uncertainties. Including the follow-up scan checks, the packets apply 1,335 edits to 1,070 body lines on 86 pages. The four contents pages had no body edits. Clearing 32 lines of scan noise and folios reduced the nonblank count without shifting the source line numbers. The generator separately retains the printed body headings for §§34.6, 38.1, 39.4, 46.0, 54.3 and 60.0 alongside the distinct contents wording. The comparison still uses the preserved raw OCR, so a corrected reading can itself produce a gap signal.

All 1,737 rules, 21 numbered addenda and seven reference charts are represented. The two contents spreads have 385 numbered rows. §3.6 is an addition on p. 45. There are 54 generic leads plus separately delimited blocks including the pp. 25–26 combat example, introductions, counter corrections, notes and bibliography. Keyword searches flag 75 example lines, 145 note lines, 21 figure or diagram lines and nine counter section headings. These are line counts, including passing mentions and potentially multiple occurrences. Inspect unlabeled illustrations and lists directly.

The raw marker scan uses the existing number repairs and a broader line-start pattern that also accepts damaged delimiters. It aligns in order, then records unique remaining matches as reordered. There are 116 unpaired OCR candidates, including ordinary references and numbers, one unindexed TXT marker (the p. 1 numbering example), ten reordered matches and three headings without a paired marker (pp. 2, 48 and 70). Shared number repairs can hide systematic errors. Review the raw token against print.

Page-local word alignment ignores punctuation, case and split words. A pure insertion or deletion needs six alphanumeric characters, a replacement needs a length difference of twelve. The 60 `ocr-gap` runs have more OCR text and the 52 `copy-gap` runs have more TXT text. The range ends in the same file where it begins. `near_text` or `near_ocr` points to an approximate position in the other file. For example, OCR p. 59 line 67 includes TABLES in the §41.5 heading, while the reading copy uses the shorter contents title. Margin noise and inserted addendum labels also trigger signals. Equal-length substitutions, lost short words, signs, shared OCR omissions and column errors can pass silently.

The contents spreads, p. 8 and reference pp. 70–73 use substitute text and receive marker checks only. On pp. 7 and 9 the prose comparison excludes the replaced legends and follows the p. 7 setup paragraph across columns. Read those figures and all substituted pages directly. The queue does not compare table cells, reconstruct diagrams or infer meaning.

## Review of the 112 differences

At `c7d889a`, 46 pages had 60 `ocr-gap` and 52 `copy-gap` runs. An independent check expanded each report’s ranges and matched each page and one-based ordinal to the [inventory](../data/rule-inventory/pages.jsonl) exactly once. The scan reports cover [pp. 1–32](../data/rule-corrections/gaps/001-032.md) (22), [pp. 33–49](../data/rule-corrections/gaps/033-049.md) (39), [pp. 50–75](../data/rule-corrections/gaps/050-075.md) (26) and [pp. 76–90](../data/rule-corrections/gaps/076-090.md) (25). Repeated signals for the same print were counted separately.

The [p. 69 truck](../data/rule-corrections/gaps/050-075.md#follow-up-on-p-69-run-1) is described in all three combined exports. On [p. 84, middle column](../source/CampaignNorthAfrica.pdf#page=84), runs 4–6 refer to one damaged §62.62 C heading. [`[Fuel]`](../data/rules/scenarios.txt#L1393) remains a reconstruction. Acceptance covers the accounting of these 112 flags only. The [independent recheck](../data/rule-corrections/notes/081-085.md) at `5cd64a9` supports the column meaning. The full printed wording remains unreadable. The recheck excluded table values.

## Review of the 130 marker signals

The four reports account for all 130 [inventory signals](../data/rule-inventory/pages.jsonl) through `7314ab1`. They found no lost numbered body case among these flags.

| PDF pages | Signals | Finding |
|---|---:|---|
| [1–24](../data/rule-corrections/markers/001-024.md) | 35 | The first two rows each pair an OCR signal with a text signal. Count both signals in each pair. |
| [25–49](../data/rule-corrections/markers/025-049.md) | 50 | 40 inline references and ten contents alignment flags on p. 48. |
| [50–65](../data/rule-corrections/markers/050-065.md) | 22 | References in existing prose. Three apparent cross-reference discrepancies remain open. |
| [66–90](../data/rule-corrections/markers/066-090.md) | 23 | 21 unmatched OCR markers, one unpaired heading and one reordered match. |

Acceptance covers marker identity only. Check the [p. 90 map sources](../source/CampaignNorthAfrica.pdf#page=90) separately. The scale 1:100,000 follows General Staff No. 4076 and precedes the World (Africa) entry. Its attribution in the reading copy still needs review. S02 remains open for unflagged omissions, wording and figures.
