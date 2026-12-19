# Independent review of initial trucks, supplies and abstractions

2026-12-19 · `scenario-conditions-independent-scan-reviewer` · revision `09181b6`

I read [PDF p. 77](../source/CampaignNorthAfrica.pdf#page=77) and [p. 78](../source/CampaignNorthAfrica.pdf#page=78) and inspected the [September print](september-scan.md) before comparing the [annotation](../data/evidence/annotations/scenario-conditions.json). I also checked the [at-press addenda](../source/CampaignNorthAfrica.pdf#page=45) and the [later retyping](../ingestion/september-1979.md). The September scan SHA-256 was `293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e`.

I checked 18 records, 23 reading regions and 51 clauses from §59.4 through §59.66. Fifteen records covering 32 clauses received digest-bound acceptance. Three records covering 19 clauses retain open issues and null reviews. No reading, clause or issue was changed. The page 78 comparison covers examples and context only.

## Setup checks

- First-line assignment stays within the listed hex. Air and supply convoy pools have different placement rules. The Axis off-map exception belongs to §59.44. At-press §§3.1 and 3.62 distinguish attachment from assignment and protect truck details. The setup clauses grant no inspection rights and settle no later control dispute.
- Page 78 places 4 CCNN at C4507. Its 25 Medium and 10 Heavy yield 35 points. The 10 Light contribute nothing in the example. The separate §60.33 air allocation of 10 Light and 50 Medium illustrates the pool omitted when Air is abstracted. Specific setup modifications remain possible. The September §60.31 duplication concerns XXI Corps artillery.
- With only Air abstracted, omit both air trucks and air supplies and use §58. With Logistics abstracted, use points and Supply Units for either Air choice. Only played Air permits depots in this branch. Keep scenario adjustments distinct from the general conversion, especially later arrivals.
- Unavoidable initial excess stacking carries no penalty. No additional Supply Unit may join the excess. Normal limits resume on compliance. The carrier exclusion applies to points transporting Supply Units. Compare §§32.14 and 47.82. September §32.0 warns about testing and provides no replacement values.

## Unresolved readings and consequences

| Case | Independent finding |
|---|---|
| 59.45 | Starting cargo or motorization is free of cost and penalty. Truck supplies are additional to listed stocks. The boxed symbol and 12 sit outside the sentence. September p. 4, middle column, item 110 retains “available trucks” where the retyping drops “available”. The first sentence about load choice lacks the express start timing of the extra-stock provision. Preserve both timing alternatives. |
| 59.52 | Co-located totals form one dump. The off-map ban applies to separately listed aggregate air allocations. Page 78 §60.34 illustrates these with 1200 Ammo, 850 Fuel, 100 Stores and 100 Water. §36.17 restricts land use of airfield dumps to emergencies but does not identify separate shares after merger. Retain the access question. Dummy dumps cannot share an air facility hex. |
| 59.66 | An attached point free of men and guns may carry 1 Ammo or 3 Fuel without reducing listed dumps. No transfer to a Supply Unit is allowed. Detachment requires continued attachment to a subsidiary combat unit of the same parent while carrying that load. September §8.97 leaves this condition intact. First use is mandatory, but a missing type or insufficient amount leaves the draw question open. |

In §59.66 C a small dot precedes the opening parenthesis before “see Case”. Its status as punctuation is uncertain. Groups must be complete within a hex, including the Tripoli/Tunisia boxes. The 80 air points split into 50 for one depot and 30 for one regular unit. Of 100 other points, 90 carry three regular units and 10 remain. Even 20 cannot start with one. These are transport requirements, not expenditures. The six-point dummy transport rule in §32.32 supplies no additional setup option here.

The in-memory evidence assembly and validation passed. This review accepts no project gate.
