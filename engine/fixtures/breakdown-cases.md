# §21 breakdown at a movement stop

Hand-checked against the scans, independent of implementation. One eligible homogeneous unit on the map, constant weather and BAR, no HQ, no allocation or placement. Inputs are cumulative half-BP this OpStage (H), previous **adjusted** checked column this stage (prior), current working points (n), and ordered host dice (61 means 6 then 1). N is normal, Hot adds 1R. A dash means absent. “No” consumes no dice and leaves prior unchanged. Column shows the adjusted candidate even for a skipped repeat. Percent is the table result before the singleton exception.

## Published examples

| Case | Type BAR | Weather | H | prior | n | dice | check | column | % | broken |
|---|---|---|---:|---|---:|---|---|---|---:|---:|
| §21.34 trucks | TRUCK 2L | Hot | 70 | – | 30 | 33 | yes | 21–30 | 10 | 3 |
| §21.34 tanks | Crusader I 1R | Hot | 70 | – | 20 | 61 | yes | 51–60 | 33 | 7 |
| §21.23 first stop | M13/40 1R | N | 30 | – | 8 | 11 | yes | 21–30 | 0 | 0 |
| §21.26 +2 BP | M13/40 1R | N | 34 | 21–30 | 8 | – | no | 21–30 | – | 0 |
| §21.26 retreat +10 BP | M13/40 1R | N | 54 | 21–30 | 8 | 54 | yes | 31–40 | 25 | 2 |

The first two rows isolate the two groups in the published stack. The last three use invented strength, normal weather and dice to complete the published progression. Two road entries at ½ each, rough 8, ridge 2 and clear 4 give 15 BP. A zero loss still counts as a check, and both players’ portions share the total.

## Additional regression cases

| Case | Type BAR | Weather | H | prior | n | dice | check | column | % | broken |
|---|---|---|---:|---|---:|---|---|---|---:|---:|
| threshold | tank 2R | Hot | 6 | – | 4 | – | no | – | – | 0 |
| just above | tank 2R | Hot | 7 | – | 4 | 65 | yes | 31–40 | 50 | 2 |
| below table | TRUCK 2L | N | 40 | – | 5 | – | no* | below 4–10 | – | 0 |
| first live | TRUCK 2L | N | 41 | – | 5 | 65 | yes | 4–10 | 25 | 2 |
| hot offset | TRUCK 2L | Hot | 21 | – | 1 | 43 | yes | 4–10 | 10 | 0* |
| exact edge | tank 0 | N | 40 | 11–20 | 4 | – | no | 11–20 | – | 0 |
| half over | tank 0 | N | 41 | 11–20 | 4 | 56 | yes | 21–30 | 25 | 1 |
| jump once | tank 0 | N | 122 | 4–10 | 6 | 63 | yes | 61–70 | 50 | 3 |
| top edge | tank 0 | N | 140 | – | 4 | 64 | yes | 61–70 | 50 | 2 |
| first top | tank 0 | N | 141 | 61–70 | 4 | 64 | yes | 71+ | 75 | 3 |
| capped repeat | tank 1R | Hot | 142 | 71+ | 4 | – | no* | 71+ | – | 0 |
| shift from top | TRUCK 2L | N | 200 | – | 4 | 66 | yes | 51–60 | 75 | 3 |
| ordered A | tank 0 | N | 8 | – | 4 | 16 | yes | 4–10 | 0 | 0 |
| ordered B | tank 0 | N | 8 | – | 4 | 61 | yes | 4–10 | 10 | 1 |
| percentage probe | TRUCK 2L | N | 42 | – | 100 | 66 | yes | 4–10 | 33 | 33* |

### One point, one stop after clear entries

Independent starts, no prior, N, no roads or extra hexside costs. Each entry adds 4 BP. Each live cell uses 63 and shows column / percent / broken. The singleton ignores 10% but still records a check.

| Entries | H | tank 0 | TRUCK 2L |
|---:|---:|---|---|
| 1 | 8 | 4–10 / 10 / 0 | no* / below / 0 |
| 2 | 16 | 4–10 / 10 / 0 | no* / below / 0 |
| 3 | 24 | 11–20 / 25 / 1 | no* / below / 0 |
| 4 | 32 | 11–20 / 25 / 1 | no* / below / 0 |
| 5 | 40 | 11–20 / 25 / 1 | no* / below / 0 |
| 6 | 48 | 21–30 / 33 / 1 | 4–10 / 10 / 0* |

## Source decisions and conditional results

- [Original scan](../../source/CampaignNorthAfrica.pdf), pp. 32–34, §§21.11–14, 21.21–29, 21.31–38. At-press pp. 45–46, §21.11 excludes HQ points. September 1979 Addenda (grog.pdf p. 2) §21.12 corrects M13/40 from 2R to 1R, agreeing with §21.26. With uncorrected 2R the three columns would be 31–40, 31–40, 41–50. The final 54 still yields 25%. A discriminating replacement roll of 61 breaks 2 at 1R versus 3 at 2R (25% versus 33% of 8, rounded up).
- PDF p. 70 §8.37 Breakdown Value column. September addenda p. 1 corrects track costs and a footnote, leaving these terrain values intact. PDF p. 102 (chart p. 7) §21.38 supplies all cells. §§21.31 and 21.34 and the chart require sequential dice despite the general rule saying to add. The ordered pair above has equal sums but different losses.
- Require more than 3 BP before shifts. Round cumulative BP up once, combine BAR and weather, cap at 71+. Under §21.33 below 4–10 guarantees no loss. Skipping a pointless roll there is a convention. A procedural check under §21.24 could instead record 0% in 0–3 where applicable. At saturation use the adjusted column per §21.26. Comparing raw bands instead would allow another roll after moving from 61–70 to 71+ despite already checking at 71+.
- §21.34 equates Truck Points to TOE points for breakdown. Applying §21.35 to one truck ignores 10%. A tank-only reading would break the single truck in both starred 10% cases. The percentage probe uses the printed 33% literally. §21.34 also calls it one third, which would break 34 of 100. The published 20-point example cannot distinguish them. The probe tests arithmetic only and assumes no historical unit size.
