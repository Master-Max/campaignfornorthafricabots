# September 1979 errata transcription index

[data/external/september-1979.json](../data/external/september-1979.json) indexes the four-page later transcription identified as [spi-sep1979](../data/external/sources.json). Its recorded SHA-256 is `5db539e1fac4aea3ef152370fb732f1938307fe4b2d47ad93eb605db0a09f0fb`; the retrieved PDF matched that digest. The [transcription](https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf) is a lead, not the original printed errata. Neither its accuracy nor publisher authority has been independently established. It is separate from the at-press addenda in the archived rulebook. These records do not amend local readings, decide conflicts, or confer review status.

The inventory covers all four pages and all three columns on each page: **119 records**, one per titled item, except that the six numbered items under 4.44b are separate records. The introduction is excluded; non-operative notes are included. The index retains the printed target string, location, kind, a short description, and confirmed local rule or chart index anchors when available. The target is not necessarily the full set of affected rules. The source's page and column refer to the later PDF, not the original game scan. Entry IDs are stable identifiers, not case numbers; repeated targets are intentional. A [separate review](../docs/september-review.md) compared all 119 entries with the retyping and corrected seven summaries. All 119 remain unverified against the original printed errata. No new external PDF is committed.

Query by target or words with standard-library Python, for example:

```sh
.venv/bin/python -c 'import json; d=json.load(open("data/external/september-1979.json")); print(*[e for e in d["entries"] if "20.72" in e["target"]], sep="\n")'
```

Important comparison leads:

- **8.37 / 8.46:** The transcription's 8.37 entry changes tracks as well as chart notes. Local [8.46](../data/rules/land.md#rule-8-46) says tracks cost 1 CP per hex, so the track point needs comparison with both [8.37](../data/rules/reference.md#chart-8-37) and 8.46. No reconciliation has been made.
- **20.72:** The local [case](../data/rules/land.md#rule-20-72) says two months but its example and arrival-month table wording need separate comparison with the transcription's one-month statement. Do not assume the transcription's phrasing resolves the entire timing question.
- **Map D 2228/2328:** [D2228 and D2328](../data/semantic/hexes.jsonl) are local neighboring addresses on source page 191. The proposed escarpment is on their shared edge; existing nearby candidates concern other edges. Their existence does not confirm this edge.
- **29.1 / 29.61:** The transcription itself gives different spring endpoints in these two items. Both must be preserved and checked against original print.
- **43.12 and 62.41/63.41:** `Ju8SD` and `Beghazi` are retained as printed in the transcription; they may be transcription errors. Aircraft identification and place spelling require source comparison.

Anchors are navigation aids to existing index records, not claims that the scan has been verified. An empty anchor list means no exact indexed case was linked, not that the corresponding local evidence does not exist. The retyping check does not verify the original printed document. Chart cell, counter and map cross-references beyond these anchors remain to be checked. G1 stays open.
