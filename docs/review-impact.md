# S01/S02 review impact

Use this read-only check to triage [changes to cited evidence](critic.md#4-change-the-order-of-acceptance). Keep the commit ID or frozen directory that accompanied the decision under review. Run from the repository root with the project environment. The commands read local records only and need no PDF or remote history.

```sh
.venv/bin/python -m campaign.review_impact --dependents chart-8-37
.venv/bin/python -m campaign.review_impact --dependents sep1979-021 --json
.venv/bin/python -m campaign.review_impact --base "$REVIEW_COMMIT"
.venv/bin/python -m campaign.review_impact --snapshot "$FROZEN_TREE" --json
.venv/bin/python -m unittest tests.test_review_impact
```

Set `REVIEW_COMMIT` to a locally available Git revision. The report prints the resolved commit ID. Alternatively, set `FROZEN_TREE` to a separate saved repository root with the same relative data paths. Both compare against the current working tree, including uncommitted inputs. A directory snapshot needs the [inventory](../data/evidence/index.json), pilot and all annotation batches, referenced rule TXT files, [terrain chart](../data/terrain-review/chart.json), [source registry](../data/external/sources.json), [September entries](../data/external/september-1979.json) and [print comparison](../data/external/sep1979-crosswalk.json) as they existed at the time. An older tree may predate the chart or print comparison. Their introduction is visible to the comparison.

**Keep the base fixed until independent disposition.** Comparing to a moving branch or to the rebuilt tree itself can hide earlier changes. Record affected decisions, input revisions, paths and the fresh reader’s disposition in the review history. A rebuild, new local digest or clean comparison grants no renewal. This command neither changes [formal review status](evidence.md) nor approves gameplay use or a gate.

## Reading the report

- `--dependents` shows paths from a named input to its direct and transitive users. Try `addendum-3-6`, `rule-7-12`, `data/terrain-review/chart.json` or `print/sep1979-021`. JSON includes the direct list and recorded annotation statuses.
- `inputs` reports relevant additions, deletions, changed components, edge changes and unresolved inputs in either tree. An unchanged unknown such as unchecked §52.6 addenda remains visible. Missing evidence never supplies a default value.
- `affected_annotations` includes drafts and disputes. JSON provides each affected anchor’s base and current status and a shortest path per cause, preferring the current path if both exist. Each graph is traversed separately with a visited set. This preserves removed citations, handles cycles and avoids joining edges that never coexisted. An annotation absent from the generated inventory can appear as `unbuilt`, a diagnostic only.
- `requires_scrutiny` lists affected decisions recorded as reviewed in either tree, including newly recorded reviews. Hold reliance on those decisions pending independent reconciliation. For example, changing note 8 or its attachment changes the chart input, which reaches §8.35 through chart 8.37 and §8.37 even when §8.35’s intrinsic digest still matches.
- Exit 1 means reviewed decisions require scrutiny. Exit 0 means the query succeeded or no reviewed decision was flagged. Open disputes and incomplete coverage can remain. Exit 2 indicates bad arguments, an unknown query, an unavailable revision or unreadable required inventory.

## Scope and limits

The check compares complete indexed rows and the recorded source hash, checks local digests, and detects divergence from authoritative annotations before a rebuild. It also compares each TXT heading through the line before the next indexed heading in that file. This coarse boundary can include unrelated matter or miss continuations elsewhere. It does not verify scan content, OCR, schema compliance or the completeness of references. Run the separate [evidence checks](evidence.md#rebuild-and-check) for structural validation.

Every explicit, contextual, incoming or addendum link is an input to the annotation recording it. Incoming links also connect the actual citing case back to the cited case. Both annotation and issue addenda count. The printed §8.37 pointer links to the whole chart, including findings, note text and attachments, provenance and later proposals. The September comparison uses recorded local anchors, the embedded correction, related rules in the scan proposals, the matched print entry when available and the two registry sources. These are leads with separate provenance. No correction is applied.

This conservative scope may flag editorial edits and entire connected groups. Indexed-only targets can serve as change detectors without an independently reviewed interpretation. Unlinked prose, additional external sources, raw reader files awaiting a chart rebuild and changes outside the named inputs require separate inspection. Run the chart and September source checks independently. No list here measures semantic coverage or gameplay readiness.
