# September 1979 formation tables · S06

The [crosswalk](../data/external/sep1979-formations/assessment.json) covers the three boxed division tables in the [printed September scan](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf). Its SHA-256 is recorded alongside both capture hashes. This is a separate source from the [later transcription](../ingestion/september-1979.md) and the local at-press corrections. No PDF is distributed here.

I inspected enlarged pages 3–4 before comparing [A](../data/external/sep1979-formations/a.json) and [B](../data/external/sep1979-formations/b.json). The formation headings, type, basic morale and all 258 cells agree with the print after normalizing spacing and multiplication signs. The six column headings in the crosswalk come directly from the scan. Both readers captured the same meaning for each note. A includes the marker in its summary and B records it on the row alone. Neither reported uncertain cells.

| Key | Division | September PDF | Rows | Arrives |
|---|---|---|---:|---|
| 61 | Sirte | 3 upper | 14 | 3/10 |
| 62 | Marmarica | 3 lower | 14 | D |
| 63 | Cirene | 4 lower | 15 | D |

Each row ID ends with the two-digit printed row position within that formation, counting the divisional HQ first and wrapped weapons as one row. Empty strings are printed blanks. Keep literal N, D and 3/10 distinct. Table membership alone supplies no explicit attachment statement.

Both tank rows have blank ID and TOE cells. Note a names Libyan Tank Command as parent and identifies the division as the initial attachment. The [local scan](../source/CampaignNorthAfrica.pdf) p. 149 lists both under Aresca with code k and nine CV33s each. Its note b agrees on the attachments. Page 78 §60.31 places them at C3918 and C4120 respectively, spelling the former division “Marmarcia”. These local readings remain separate.

## Candidate limits

The [counter inventory](../data/semantic/counters.jsonl) supplies exact Italian ground front-label matches. All point to guide p. 91 sections 1–2 and color sheet p. 182. Even a single match remains provisional. Nine machinegun, anti-tank and engineer rows share numeric labels within their divisions. The guide also shows 61 and 62 under 102 Trn at section 1 row 6 columns 15–16. Page 45 section 1 A identifies those HQs and the three Cirene HQs as missing stripes. The crosswalk retains the conflicting matches in candidate_ids and flags them in other_parent_ids. No physical identification, comprehensive counter review or gate acceptance follows from this comparison.

## Offline use

Run from the repository root. Without arguments the command checks both frozen hashes, compares the readings, rebuilds the candidate sets in memory and checks the saved assessment. Queries return JSON with lineage. A missing query result exits 1. Use --write only to regenerate the assessment.

```sh
.venv/bin/python -m campaign.september_formations
.venv/bin/python -m campaign.september_formations 61
.venv/bin/python -m campaign.september_formations sep1979-62-14
.venv/bin/python -m campaign.september_formations 'LXIII(L)'
.venv/bin/python -m unittest tests.test_september_formations
```
