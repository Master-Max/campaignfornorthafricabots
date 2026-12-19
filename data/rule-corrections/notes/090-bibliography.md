# P. 90 map bibliography scale

The flagged attribution is a **reflow error**, not a discrepancy in the supplied print. The third column of [PDF page 90](../../../source/CampaignNorthAfrica.pdf#page=90), at the end of the map sources, prints “Geographical Section, General Staff No 4076.” followed immediately on the next line by “1:100,000”; a visibly separate entry then starts “World (Africa). 1:1,000,000”. This targeted scan inspection was triggered by the [marker report](../markers/066-090.md). The [OCR lines 105–107](../../ocr/090.txt#L105) preserve that order and line break. The scale belongs to No 4076; World (Africa) has its own 1:1,000,000 scale.

At `28aff64`, the extracted [campaign notes lines 135–137](../../rules/campaign-notes.txt#L135) put a paragraph break before 1:100,000 and joined it to World (Africa). The same break appeared in [combined TXT](../../rulebook/rulebook.txt#L12490), [Markdown](../../rulebook/rulebook.md#L17320), and the bibliography record `block-p090-l81` in [JSONL](../../rulebook/blocks.jsonl#L2167). The existing [page corrections](../086-090.json) had no correction for those lines.

The two [page corrections](../086-090.json) move the scale from line 137 to line 135. Rebuilding the split copies and then the combined rulebook using the [extraction workflow](../../../ingestion/README.md) preserves the paragraph break, all line numbers and all anchors. Only the text of `block-p090-l81` changed among 2,167 blocks. The OCR and PDF remain unchanged.

Independent review of `28aff64` through `64962ec` accepted the scale correction. All indexed rule records, including §65.0, stayed byte-identical. No review status changed.

The original [review impact](../../../docs/review-impact.md) check assigned the rest of the file to §65.0 and reached 647 annotations, flagging 262 reviewed decisions. The corrected check locates the standalone “DESIGNER’S NOTES” heading on p. 89 in each snapshot’s TXT using the [inventory definition](../../../ingestion/rule_inventory.py). It keeps all preceding §65 prose. A missing or ambiguous boundary retains the full tail and reports the problem.

Replaying those two commits with the corrected check found **zero changed indexed transcripts and zero reviewed decisions requiring scrutiny**. The one reported input and one affected annotation both concern §52.6, whose addenda were already unchecked in both snapshots. Comparing `64962ec` with itself gives the same report.
