# Independent methods audit · 2026-12-19

**Historical audit.** Counts and file readings below describe the audited revisions. The [current workflow](backlog.md#superseding-workflow-decision) supersedes the execution hold recommended in section 4. See [current coverage](../data/evidence/coverage.json), [the subsequent fraction correction and review](foundations-review.md), the [p02 recheck](map-recheck.md) and [revised blind handoff](review-assignments.md).

**Keep G1 open.** G0 establishes reproducibility of an archive. The [evidence totals](../data/evidence/coverage.json) cover 1,765 indexed headings with zero reviewed, 13 proposed clauses and two open issues. They give no denominator for unindexed print. This spot check covers the pilot through `da599b2`, [external registry](../data/external/sources.json) at `d1376dd` and the rule inventory at `6c3f617` and Living Rules comparison at `ab55453`. It grants no source approvals.

## 1. Reopen matching readings before calibrating map extraction

I rescored [east and west](../data/map-benchmark/readings/) with [the pilot scorer](../visualization/map_benchmark.py). Each observation here is one layer at one address. Adjacent sides and layers share evidence.

| Packets | Both absent | Same nonempty set | Disagree | Either unknown |
|---|---:|---:|---:|---:|
| Geographic p01–05 | 222 | 15 | 1 | 2 |
| Challenge p06–07 | 73 | 19 | 2 | 2 |

On **p02** both readers mark water absent at `E1030/E1130` and `E1130/E1230`. The scorer counts the detector's two major rivers as extras. In the unlabeled source crop the diagonal grid lines run inside the blue ribbon near (617,442) and (617,279) respectively, with blue on both sides. Compare the major river symbol on the [p188 key](../source/CampaignNorthAfrica.pdf#page=188). I would reopen both calls along with the disputed `E1130/E1131`. The two readers also agree on road **and** railroad across `E1029/E1130` and `E1130/E1229`, where the route candidates give road alone. A single network can look plausible while losing a parallel crossing.

Have a fresh reader trace the two banks and rail ties through a wider [p192](../source/CampaignNorthAfrica.pdf#page=192) window before seeing labels or votes. Record vertices, both endpoints, along versus across, uncertain spans and marked flank. Adjudicate every detector conflict with agreement, plus sampled matching negatives and positives. Keep exclusions visible. Use separate unseen geographic blocks for later evaluation. The seven selected pairs cannot estimate board accuracy. S04–05 still require both original seam views, reciprocal directions, verified addresses, every layer and explicit unresolved coverage.

## 2. Make the scan define coverage

[§8.31, p14 middle](../source/CampaignNorthAfrica.pdf#page=14) prints **½ CP** for motorized road movement. [OCR line 130](../data/ocr/014.txt#L130) and [reading copy line 937](../data/rules/land.txt#L937) both give `% CP`. The inventory's p14 gap list misses it. Its prose comparison aligns derived words, discards punctuation and filters short differences. Even a perfect OCR-to-copy match propagates the original error.

Start S02 with a page, column and region ledger independent of the heading list. Require a disposition for every block, including figures, continuations, unnumbered steps and incidental numbers. Separately double-enter signs, fractions, negations, units and references. Retain the corrected [p12 outline](rule-review-01.md) as a regression case. The earlier `ae7eb93` report included I and lost G.4. The scan shows H then J, G.4 and a Player B repeat after L, as corrected in `2a70d6d`. Check hierarchy and repeats separately for each schedule. Do not transplant that repeat into §48.

## 3. Keep print, corrections and interpretation independently queryable

- [Chart 8.37, p70](../source/CampaignNorthAfrica.pdf#page=70) places note 11 on motorized P. [The CSV](../data/terrain.csv#L22) only retains a row note. Preserve exact cells, spanning headers and superscript attachment before interpreting scope. The chart prints 1 for Track alongside note 8. [§8.46, p15](../source/CampaignNorthAfrica.pdf#page=15) also states 1 CP per hex. The [September transcription](../ingestion/external-sources.md) p1 favors halving terrain cost and moves note 4 from Swamp to Major City. A chart-only patch leaves conflicting prose. Cross-link and review all affected clauses and exceptions together.
- The [p191](../source/CampaignNorthAfrica.pdf#page=191) escarpment band breaks at `D2228/D2328`. September p1 adds an escarpment without naming the higher hex. Living Rules `c876922` gives `up=D2328`. Direction changes vehicle restrictions under §§8.35 and 8.42. Keep direction unresolved. The [comparison](../ingestion/living_map.py) now records the correction with unknown direction separately from raw presence. Keep its disposition separate through acceptance.
- [Counter addenda p45](../source/CampaignNorthAfrica.pdf#page=45), section 1 A prints `101 Tst`, B says 101st Trieste but prints `102 Tst`. [Face](../source/CampaignNorthAfrica.pdf#page=182) `s01-r04-c14`, [guide p91](../source/CampaignNorthAfrica.pdf#page=91) and [OA p151](../source/CampaignNorthAfrica.pdf#page=151) support `101 Tst`. Preserve both target strings. For `s01-r05-c19`, matching IV/66 artwork still needs correction E. S06 needs separate physical, printed, formation and corrected identities. S07 likewise needs ownership, visibility, timing and authority for each field beyond a successful form round trip.

## 4. Change the order of acceptance

1. Freeze source families and a discrepancy ledger first. The September file is a later retyping pending print verification. Archive OCR shares the scan. Living Rules uses the VASSAL redraw, scan material and community transcription. Compare their claims as leads. Never count descendants as independent witnesses. Map zero-based upstream scan references to verified one-based local pages.
2. Pilot the full review process on the cases above before scaling. Assign separate fresh source-only packets, freeze both outputs, then reveal reconstructions and candidate values for comparison. At the audited revision the [assignment guide](review-assignments.md) included a reconstruction in map inputs. Reserve it for the assisted pass. Record reader, input hashes, scope, examined denominator, disagreements and an independent disposition.
3. Complete S02–07 inventories and reviews under [the existing dependencies](backlog.md). For S08–16 link conditions, actor, mode, timing, exceptions, quantities, rounding, visibility and outcomes to exact evidence. [Review digests](../ingestion/evidence.py) bind a record locally. Changing a referenced interpretation can leave that digest unchanged. Track reverse dependencies and reopen affected decisions. Test by changing a cited chart footnote in a fixture and requiring dependent approvals to lapse.
4. Require S17 paper cases and S18 independent reconciliation, including negative cases, unresolved counts, evidence digest and recorded lead acceptance. Keep execution, gameplay views and bots on hold.

## Reproduce the checks

Run in Bash at the repository root. The 19 focused structural tests passed alongside the discrepancies above.

```sh
.venv/bin/python -m campaign.lookup rule 8.31
.venv/bin/python -m campaign.rule_inventory --check
.venv/bin/python -m campaign.rule_inventory --page 14
.venv/bin/python -m campaign.map_benchmark export p02 build/critic-p02
for packet in p01 p02 p03 p04 p05 p06 p07
do
    .venv/bin/python -m campaign.map_benchmark score data/map-benchmark/readings/{east,west}/"$packet.json"
done
.venv/bin/python -m campaign.map_review D2228 --radius 1 --export build/critic-D2228
.venv/bin/python -m unittest tests.test_evidence tests.test_rules tests.test_map_benchmark tests.test_charts tests.test_counters
```
