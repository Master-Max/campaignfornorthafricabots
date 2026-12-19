# S09 independent review of §10

On 2026-12-19, `s09-control-independent-reader` checked [the packet](../data/evidence/annotations/control.json) at `52c2e5c` against [p. 17 right](../source/CampaignNorthAfrica.pdf#page=17) and [p. 18 left and middle](../source/CampaignNorthAfrica.pdf#page=18). All 27 regions cover the cited text, including the §10.15 page join and §10.31 column join. The six arrows above §10.0 agree with the prose. All 25 records and 49 clauses were checked. The 16 acceptances and nine change requests bind the original annotations. All 13 author issues remain open. No gate decision follows.

[At-press pp. 45–46](../source/CampaignNorthAfrica.pdf#page=45) contain no direct §10 amendment. §§3.61–3.62 constrain disclosure and §12.0 defines artillery for that section. The [September scan](september-scan.md) (`grog.pdf`, SHA-256 `293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e`), p. 1 middle, excludes the non-Phasing player from §10.3. A target can still owe three CP under §11.21.

## Changes requested

| Case | Evidence and unresolved effect |
|---|---|
| 10.11 | A stack needs more than one Stacking Point and at least ten Raw Defensive Close Assault Points. Counting excluded units toward either total can change who projects. |
| 10.21 | Applying §8.13 occupancy to entry feasibility would prevent ordinary mutual control under §10.27. The Salt Marsh example supports a terrain test. |
| 10.23 | The printed §8.7 leads to rail. §§8.65–8.66 give two or four CP. Reconcile [Phase versus Segment](reaction-review.md) and §15.81 Contact. Carry the §27.34 raider exception through the wait clause. §§13.21–13.27 contemplate voluntary entry followed by a stop, unlike the general retreat ban. |
| 10.26 | Counting the mover itself could erase its own stop. Determine whether other Friendly combat occupancy also protects Reaction, rail and §10.36 retreat. |
| 10.29 | Alone during the Enemy phase differs from immediate capture without combat companions in §3.36. September pp. 1–2 clarify HQ values and Engineer entry, leaving mixed non-combat stacks open. |
| 10.31 | Additional reviewer finding. §11.0 identifies attacks before Barrage. Pins and Retreat Before Assault can change eligibility or remove targets before allocation. Specify whether to reassess and how to handle a Probe below basic −4, potentially announced only afterward (§15.94). §15.96 uses a different, adjusted test for CP. |
| 10.32 | Printed §12.42 describes the table. §12.44 and September p. 1 limit pinning to the target. Rechecking after all Barrages can exempt the remaining group. |
| 10.34 | Local ÷ 10 agrees with §§11.3 and 11.34–11.35. Printed §11.32 has + 10, changed to × by September. Specific targets under September §12.44 leave open whether concentrated fire satisfies the hex minimum. |
| 10.36 | Preserve “playing” and provisional payment. Compare three hexes plus three additional DP with §15.34’s one hex or relief by another attacker. Separate §15.29 non-allocation from inability. Occupancy under §10.26 may change surrender on forced entry. |

Validated with `campaign.evidence.validate(campaign.evidence.assemble())` in memory. Generated inventory and coverage were left untouched.
