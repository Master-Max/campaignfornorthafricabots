# S03 · Terrain Effects Chart

[PDF p. 70](../source/CampaignNorthAfrica.pdf#page=70) prints §8.37 in one panel. The [cell record](../data/terrain-review/chart.json) is a provisional transcription. **Nine positions remain unresolved.** This packet grants no review status to other charts, the [older CSV](../data/terrain.csv), the generated rulebook or gameplay interpretations.

## Inspect one position

Run from the repository root with the original PDF available.

```sh
.venv/bin/python -m campaign.terrain_review --row 'Major River' --column motorized
.venv/bin/python -m campaign.terrain_review --note 11
.venv/bin/python -m campaign.terrain_review --row Road --column breakdown
.venv/bin/python -m campaign.terrain_review --column stacking
.venv/bin/python -m campaign.terrain_review --findings
.venv/bin/python -m campaign.terrain_review --lead
```

Rows take the printed name without a raised number, or a position such as `r21`. Column keys in print order are `label`, `nonmotorized`, `motorized`, `breakdown`, `barrage`, `anti_armor`, `close_assault` and `stacking`. The query returns the row label and relevant headers for context. Only `attached_to` identifies the positions carrying each superscript. For example, note 11 sits on Major River's motorized `P`. Note 1 sits between “Stacking” and “Limit” in the header. The CSV flattens these into row notes.

## What the scan shows

The 28 printed lines comprise 27 data rows and the Fortifications heading above three indented levels. All 224 positions include the label column and the heading line. There are 189 data positions after removing labels and that line. The panel also has eight leaf headers, two group headers, five legend entries, 13 notes and 22 raised note marks. The group titles cover both CP columns and all three combat columns respectively. Units follow the headings, legend and terminology of notes 1, 6 and 8. The unit field does not assign a value to a mark.

The transcription uses `[n]` at the superscript location and `1/2` for ½. It joins wrapped lines and omits typographic emphasis. A plus sign is retained. A blank, a dash, a printed zero and a continuation have different kinds. A continuation points back to the start of the printed text. No text or cost is copied across the span. Unresolved positions have a null literal and retain the alternatives under `findings`.

| Printed position | Comparison and disposition |
|---|---|
| Heading tiers | A entered leaf titles. B prefixed five of them with the spanning titles and a separator. The scan stores both tiers separately. |
| Road, Breakdown | A read ½ and B read ¼. The curved base of the denominator matches the 2 above in Major City. The scan reading is ½ with raised 6. |
| Heavy Vegetation, Breakdown | Both entered 3. A separate dot follows the digit on the baseline. Its origin remains open. |
| Village/Bir/Oasis and Railroad | The statement extends from non-Mot through Breakdown. Both readers continued it through Stacking. B flagged uncertainty. No further lettering or boundary settles the extent. The last four positions in each row remain open. |
| Enemy Minefield, Mot | Both entered `+CPA`. B flagged the letters. The enlarged scan supports `+CPA`. Its meaning is outside this transcription. |
| Note 1 | A preserved “anit-aircraft” in lines one and three. B regularized both. The scan spells the middle occurrence “anti-aircraft”. |

## Original print and later corrections

The [§8.37 pointer on p. 14](../source/CampaignNorthAfrica.pdf#page=14) refers to the chart. [§8.46 on p. 15](../source/CampaignNorthAfrica.pdf#page=15) gives 1 CP per hex along tracks, halves most hexside crossing costs and separately halves the normal breakdown cost. The chart prints 1 in each Track CP position and a dash under Breakdown, all with note 8. Note 8 describes halving and includes a downhill escarpment exception. Compare §§8.33, 8.41 and 8.42, plus note 9, before interpreting it. Note 4 is printed on Swamp although its text describes fortification levels.

The [September addenda scan](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=1) has §8.37 in **p. 1, middle column**. It moves note 4 to Major City and favors note 8 over the printed 1, giving half the terrain cost for tracks. The [later retyping index](../data/external/september-1979.json) records this under `sep1979-021` at **p. 1, column 3** of that edition. These are two versions of the same correction. The record keeps separate source IDs, page locations and hashes. The printed scan was inspected directly and its digest is recorded with the reading. The offline rebuild uses that reading without downloading the external PDF.

Neither change is applied here. The Track correction also conflicts with §8.46. Review terrain benefits for trucks under the [at-press §12.46 clarification](../source/CampaignNorthAfrica.pdf#page=45) and simplified stacking under §32.9 separately. The [pp. 45–46 addenda](../source/CampaignNorthAfrica.pdf#page=45) have no direct §8.37 or §8.46 entry.

## Rebuild and invalidate

The inputs are [reader A](../data/terrain-review/readers/a.json) at `e32a279`, [reader B](../data/terrain-review/readers/b.json) at `06d39e2`, and the [scan comparison and dispositions](../data/terrain-review/resolutions.json). Both readers worked from p. 70. The comparison used the full page and enlarged details. Its independent grid captures the physical extent of the lettering. It is an assisted review, with access to the older CSV and audit. The scan record retains the original PDF hash and the SHA-256 of the sole compressed image stream on p. 70.

```sh
.venv/bin/python -m campaign.terrain_review --check
.venv/bin/python -m campaign.terrain_review --check --strict
.venv/bin/python -m unittest tests.test_terrain_review
.venv/bin/python -m campaign.terrain_review --write
```

The ordinary check rebuilds in memory and requires identical bytes. Strict mode additionally returns 1 for open findings, currently the dot and the span extents. Invalid inputs and stale output return 2. Queries also check freshness. Only `--write` regenerates the cell record. Preserve the original readings when reopening a comparison. Changed reader bytes or scan text require a fresh review of the affected findings before updating their fingerprints. The scan reading and retyping entry fingerprints use UTF-8 JSON with sorted keys, literal Unicode and Python's default spacing. A reproducible record leaves S03 and G1 open.
