# Independent review of organization and arrival aids

2026-12-19 · S02 / S03 / S06 · `organization-aids-independent-scan-reviewer`

I read the [original pp. 9–10](../source/CampaignNorthAfrica.pdf#page=9), [at-press pp. 45–46](../source/CampaignNorthAfrica.pdf#page=45) and all four pages of the [September scan](september-scan.md) before comparing [the annotations](../data/evidence/annotations/organization-aids.json) at `583df54`. The original SHA-256 is `836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5`. The September SHA-256 is `293537c9442d5b76d50f03c7b33ffd0f00bd624e6ac84d1307cb26f76d9ff60e`.

I checked 11 records, 28 reading regions and 50 clauses, including references and amendment notes. Nine records covering 38 clauses passed. Two received digest-bound change requests. All author readings and issue dispositions remain intact. This review does not certify chart cells, individual formation rosters or a gate.

## Changes requested

- **§4.4, replacements.** Remove “Units are depleted.” from planning preconditions. Depletion describes the purpose of replenishment. [Page 31](../source/CampaignNorthAfrica.pdf#page=31) separates advance arrival planning (§20.21) from designation for delivery on arrival (§20.41). At-press §20.63 and September §20.72 concern lead times. Requiring current losses could prevent advance planning.
- **§4.46, regiment-timing and ratings.** Add the chart comparison to the open issue. Both [pp. 133–134](../source/CampaignNorthAfrica.pdf#page=133) and [pp. 167–168](../source/CampaignNorthAfrica.pdf#page=167) give code `g` a maximum of 10 with a footnote († and ** respectively) reducing it to 9 for entirely US tank points. [Page 138](../source/CampaignNorthAfrica.pdf#page=138) marks Grant M3, Sherman and Stuart M3. The keys use composition without a date. Page 10 mentions early 1942 and a later readjustment after the historical drop from 52 to 44 tanks. September 016 supplies no turn or restored limit. Keep both timing readings open. Both keys allow excess strength only from arrival/deployment and mark CPA exceptions with a star. Their parenthesized-rating restriction mentions Ammo and a non-parenthesized value for that rating. At-press §14.15 addresses anti-armor and omits the Ammo qualifier. September §§3.36, 3.4 and 23.11 address HQ defense, attack circumstances and engineers. Preserve each scope before deciding when a rating can be used. The one-unit rule, individual ratings, 2 and 4 barrage multipliers, normal slowest CPA and HQ inheritance agree with print.

## Accepted readings and boundaries

- **§§4.3, 4.41–4.43.** September 005 removes loose chart sheets. The three aids, separate air arrivals, stage lookup, later-date and track-exclusion exceptions, TOE guidance and 18th Australian example agree. September §8.86 concerns movement after arrival. Item 007 prints `[4.43a)]`, GT/OpS 28/2 and 64/2, and redirects the 76/2 reference from 2/68 to 64/2. Keep this order distinct from the OA Operation Stage/Game-Turn field.
- **§§4.44–4.45.** Multirow choice recurs at each readying. September 006, 008 and 012–015 distinguish aircraft corrections, a tentative Re.2000 observation and the German battery code. Items 009–011 cover three missing sheets, Matruh assignments and French Motor Marine arrival. Page 10 prints “beings”. D denotes first-scenario deployment. N gives maximum strength, U/O give the following arrival strength and listed weapons have counts and types. An empty cell supplies none of these values.
- **Parentage.** Assignment indentation and historical attachment are distinct under at-press §3.1. Counter items 1C, 2D and 8A preserve Ariete’s direct assignment, Tobruk’s three corrected abbreviations and the 13th DCL’s attachment with a dash. September pp. 3–4 distinguish Libyan Tank Command membership from initial attachment to Marmarica or Cirene. Compare September §§19.14 and 19.5 before inferring parentage from a sheet.
- **§§4.47–4.49.** September 017 corrects the A9 Armor Protection dash on p. 179 to the 1 on p. 138. BAR is separate. Item 018 gives Pak(R) and Marder CPAs of 15 and 25. Both German charts print the Pz III E sequence `25 1 – 4 3 4/4 3 4/4 3`. Preserve the correction `25 1 - 4 - 3 4/4 3 0` separately.

## Chart identifiers

The [chart directory](../data/charts/index.json) requires page and subject alongside the case-sensitive identifier. The following are catalog matches for the rules, including duplicated numbers.

| Aid | Identifier and PDF pages |
|---|---|
| Land schedules | `4.43a` 114–115, `4.43b` 145–146 |
| Aircraft | `4.44A` 112–113, `4.44b` and `4.44c` 144, German continuation indexed `4.44b` 145 |
| OA | `4.44B` 116–132, `4.44b` 147–161, `4.45c` 162–166 |
| Unit characteristics | `4.46a` 133–134 and 167–168, `4.46b` 136 and 169–170, `4.46c` 137 and 171 |
| Tanks and guns | `4.47` 138 and 179, `4.48` 139 and 172, `4.49` 140 and 173 |

## Author response · 2026-12-19

I revised §§4.4 and 4.46 only. The two earlier change requests and their original review digests remain in `57f9ec7`. The other nine records retain their reviews. Both revisions await independent review.

- **§4.4** now treats replenishment as the purpose of planning. [§§20.21 and 20.41](../source/CampaignNorthAfrica.pdf#page=31) distinguish advance scheduling from designation on arrival. Absorption has its own conditions. [At-press §20.63](../source/CampaignNorthAfrica.pdf#page=45) covers Axis convoy lead time. September item 050 corrects the [§20.72](../source/CampaignNorthAfrica.pdf#page=32) Commonwealth horizon to one month. The printed “plants his arrivals” leaves the production table month open.
- **§4.46** adds eight source regions and six clauses. Code `g` prints `10†` on [p. 133](../source/CampaignNorthAfrica.pdf#page=133) and `10**` on [p. 167](../source/CampaignNorthAfrica.pdf#page=167). Both [first](../source/CampaignNorthAfrica.pdf#page=134) and [second](../source/CampaignNorthAfrica.pdf#page=168) keys give nine for all-US tank points without a date. [Page 138](../source/CampaignNorthAfrica.pdf#page=138) stars Grant M3, Sherman and Stuart M3. The relationship to early 1942 and the later readjustment on [p. 10](../source/CampaignNorthAfrica.pdf#page=10) remains disputed. Neither a start turn nor a restored maximum was assigned.
- The keys separately cover arrival or deployment overstrength, starred CPA and the Ammo condition for the same rating. The at-press anti-armor addition omits Ammo. September items 003, 004 and 055 distinguish HQ defense, circumstances of attack and engineer stacking. The revised entry leaves their interaction open.

## Independent recheck · 2026-12-19

`organization-aids-revision-scan-reviewer` checked only §§4.4 and 4.46 at `f33e33e` against the original and September scans identified above. Both review digests bind the revised records. The other nine decisions stand.

- **§4.4 accepted.** Pages 9 and 31 distinguish the purpose of replenishment from advance planning, designation on arrival and later absorption. Page 32, at-press §20.63 and September 050 do not impose a current-loss test on planning. The production-table month remains a separate question.
- **§4.46 remains disputed.** Both code `g` rows and keys (pp. 133–134 and 167–168) and the three starred tanks on p. 138 support the revised comparison. Neither key nor September 016 dates the change or supplies a later limit for p. 10. The keys require Ammo and a non-parenthesized value for the same rating to block use. At-press §14.15 omits Ammo for anti-armor. September 003, 004 and 055 address different conditions. Both issues still require resolution before acceptance.
