# September 1979 printed addenda comparison

This [crosswalk](../data/external/sep1979-crosswalk.json) is an assisted reading pending independent review. It compares the [printed scan](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf) with the [retyping](https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf) and its [119 summaries](../data/external/september-1979.json). The [source register](../data/external/sources.json) distinguishes both PDFs from the archive's at-press addenda. The physical exemplar remains unverified. No game rule, chart, map, scenario, index description or approval changes here.

## Find a reading

From the repository root, run any of the following offline.

```sh
.venv/bin/python -m ingestion.september_scan find 30.57
.venv/bin/python -m ingestion.september_scan find sep1979-090
.venv/bin/python -m ingestion.september_scan find 009
.venv/bin/python -m ingestion.september_scan find 63.41
.venv/bin/python -m ingestion.september_scan check
.venv/bin/python -m unittest tests.test_september_scan tests.test_september
```

Case lookup matches headings, including either member of a pair, and returns all six numbered items for 4.44b. It does not search references inside paragraphs. Exit codes are 0 for success, 1 for no matches and 2 for input or check errors.

Each result gives the printed page and column (one-based, left to right), approximate top in PDF points from the page top, heading, printed designation and a short paraphrase. Brackets and typographic quotes are normalized. The nested `retyping` position belongs to the later PDF. The CLI joins the unchanged summary as `index`. A `difference` records selected variant readings across the three layers. A `note` flags context, summary limitations or unresolved issues. Absence of a flag means no specific exception recorded in this pass. This is not a character-by-character collation.

## Coverage

I read the enlarged printed columns in order, compared the retyping text and index, then enlarged individual readings again and checked suspect retyped glyphs against rendered pages. All 119 starts have corresponding records in order. No additional separately headed prose correction was found.

| Print PDF | Left | Middle | Right |
| --- | --- | --- | --- |
| 1 | 001–013 | end 013, 014–030 | 031–047 |
| 2 | 048–067 | end 067, 068–088 | 089–106 |
| 4 | 107–109 | end 109, 110–113 | end 113, 114–119 |

The continuations cover Re.2000, port limits, TOE and the start of the text to disregard in 60.45. In the retyping, 091 crosses from p. 3 left to middle. The print title says ADDENDA and the retyping says ERRATA. Both include the introductory note. MAPS precedes 001 and RULES starts at 002. The 4.44b introduction covers 009–014. The map, non-operative notes, examples and combined corrections remain in scope.

Print 009 points to pp. 3–4. The retyping points “below” but lacks all three formation sheets. The two tables on p. 3 and the table below the prose on p. 4 are inventoried in `outside_entries` alongside the front matter and shared introduction. Table cells and accompanying notes belong to the [separate formation comparison](../ingestion/september_formations.py).

## Readings to recheck

| ID | Print observation | Retyping and index implications |
| --- | --- | --- |
| 006–007 | 4.4b and 4.43a) | Both labels occur in print, including the unmatched parenthesis. |
| 041 | −17 and −26 are examples under 6.26 | Summary makes −26 sound like a required threshold. |
| 050 | Both copies say “plants” | Summary chooses arrival month. Timing remains open. |
| 052, 079 | Apparent italic 1R and apparent IL | Retyping and index give IR and 1L. Compare I and 1 before interpreting either. |
| 063–064 | Spring March III–June II versus March IV–June III | Conflict already in print. |
| 067 | “an incoming capacity” | Retyping introduces “Air” and the summary repeats it. Both PDFs switch from stage to turn in the Tobruk example. |
| 090 | Ju88D and FW 220 | Retyping and index give Ju8SD and retain FW 220. |
| 102, 104 | can carry, can ship | Retyping gives call carry, want to ship. Summary omits the latter distinction. |
| 110 | Available trucks at scenario start | Retyping and index omit the qualifier. |
| 112, 114 | Apparent 2S01 and a mark near ARTR | Retyping gives 2501 and ARTR. Replacements Z501 and 4RTR agree. |
| 118 | Benghazi | The index's “Beghazi as printed” reflects the retyping. |

## Reproduce the comparison

The JSON pins SHA-256 digests of both PDFs and the exact index bytes (index revision `dcad1f1906c6d2e57fc352c7846b2dc6977b18e9`). The default check validates registered source identities, the local index, order, positions, item numbers and continuations. No external PDFs are bundled or downloaded by the tool. With local copies of the linked PDFs, run the following, substituting their paths.

```sh
.venv/bin/python -m ingestion.september_scan check \
  --scan /tmp/cna-web-2/grog.pdf --retyping build/living-map/err.pdf
```

This additionally checks both actual files and the raw RGB samples of the nine print crops. The capture used PyMuPDF reporting MuPDF 1.28.7. A renderer change can affect pixels even with matching PDF bytes. To inspect a crop, use its `columns` entry and read from the indicated heading through the next heading, following any `continues` location. For example, to reproduce p. 2 left locally and inspect the start of 067, run the following.

```sh
.venv/bin/python - <<'PY'
import json, pymupdf
from pathlib import Path
data = json.loads(Path('data/external/sep1979-crosswalk.json').read_bytes())
col = next(c for c in data['columns'] if (c['page'], c['column']) == (2, 1))
with pymupdf.open('/tmp/cna-web-2/grog.pdf') as pdf:
    pdf[col['page'] - 1].get_pixmap(matrix=pymupdf.Matrix(3, 3),
                                   clip=col['clip_pt']).save('/tmp/sep-p2-left.png')
PY
```

Compare the corresponding retyping column visually as well as its text layer, then read the returned index description. A fresh source reading should precede disclosure of these comparisons to an independent reader. A digest match establishes revision identity only.
