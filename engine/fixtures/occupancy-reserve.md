# Friendly occupancy and reserve windows

Blind examples. Each branch starts afresh unless a sequence is specified. Use full, independent units, adequate supply, ordinary weather and legal adjacent steps without hexside extras. No enemy influence except where stated. SP means stacking points.

## Friendly movement — printed checks

Use §§9.11–9.15, 9.25, 9.29–9.35 (pp. 16–17), [§8.37](../../data/rules/reference.txt) (p. 70, notes 1 and 7) and §9.4 ([A](../../data/chart-readings/p097/a.json), [B](../../data/chart-readings/p097/b.json)). Check ordinary limits at friendly movement end and stage end. These are separate from route use during passage.

* **Exchange.** Clear hex H holds a division and battalion D (5 + 1 = 6). Battalion A waits next door. Off road, move D to empty J, then A into H. H goes 6 → 5 → 6, J ends at 1 and A's origin is empty. Another battalion cannot finish in H at 7. It can pass through to an empty neighbor, leaving H at 6. A compulsory retreat through H at 7 is barred even in transit.
* **Reverse order, open.** A stops in H before D leaves in the same segment. Under §9.31 an individual stop at 7 fails. Under §9.32 checking only when all stop permits the exchange ending at 6. Neither reading permits closing the segment at 7.
* **Separate count.** Add five unattached, unassigned zero-point companies to the original H. A sixth cannot stay despite the unchanged 6 SP. Repeat in a Major City with 8 SP already present (5 + 2 + 1). All six may stay at 8. Leave sixth-company transit outside a Major City open (§9.25 versus §9.32).
* **Road.** With full logistics, four 1-SP battalions occupy the road in Clear H. One motorized battalion enters by connected road and stops (4 + 1 = 5, ½ CP). The next motorized battalion cannot pass at road cost (5 + 1 = 6). It can enter off road for 2 CP and stop at terrain capacity, leaving only 5 on road. Instead, vacate one road place before the second arrival and it can use the road at ½ CP. In Land alone §32.9 waives the route limit, so the sixth can use road cost, but a seventh cannot finish there.

## Reserves — printed sequence and consequences

Use Land §5.2 III.F–G, §§6.14, 8.21–8.23, 11.0 and 18.11–18.26 (p. 28). §§33 and 48 likewise put designation before movement and release fourth. Each numbered cycle runs movement, breakdown, combat, then release. Repetition is optional. Assume other friendly units move in cycle 1. Costs follow §6.3 ([A](../../data/chart-readings/p096/a.json), [B](../../data/chart-readings/p096/b.json)) and §8.37.

1. **Designation and cycle 1.** Phasing player designates E, L and H as Reserve I at zero CP each. They stand still, each more than two hexes from any enemy throughout. The opponent cannot designate now. No new designation during movement/combat, no release before the fourth segment. Release E for zero CP and hold L and H. Both must flip to II.
2. **Cycle 2.** E (CPA 10, no earlier spend) may move one Clear hex for 2 CP despite distance. End still distant. L and H cannot move even one safe hex. Release L (CPA 25) for zero CP and retain H in II.
3. **Cycle 3 and later.** E cannot move again while distant despite 8 CP left. L may now move despite distance. Six Clear entries cost 12, exactly floor(25/2). A seventh at 14 is barred. If L instead skips movement, it cannot save the distance exception for cycle 4. Hold H through every remaining release. II ends at stage end without a bonus move.
4. **Independent spending checks.** Give E 2 CP already spent in the opponent's earlier portion of the stage. Four Clear entries after first release reach 10, a fifth would reach 12 and is barred. With the same prior expenditure L can afford five Clear entries after later release (2 + 10 = 12). Neither release resets expenditure.
5. **Independent combat checks.** Start each released unit at zero spend with an otherwise eligible target in range, no other costs and continued eligibility after combat. E may make one offensive non-Probe Close Assault for 5 CP. A second in a later cycle is forbidden even though 10 fits. L may make one such assault for 5 CP and earns one extra Disorganization Point. A subsequent Probe is barred despite 5 + 2 ≤ 12. In a fresh branch a single voluntary Barrage by L costs 5 and adds one Disorganization Point. Leave repeated awards, Probe penalties and E's Probe classification open.

**Reserve I movement, open.** Separately try one safe Clear step before first release. §18.22 permits it while the schedule excludes reserves. Under the specific permission, a second step or entry into enemy control is still barred. Preserve ordinary 2 CP versus waived debit as alternatives. §18.26 expressly makes only placement and release free.

## Evidence limits and software checks

See the [stacking](../../docs/stacking-review.md), [reserve](../../docs/reserves-review.md) and [Land timing](../../docs/land-sequence-review.md) reports. At-press pp. 45–46 supply no direct replacement for these cases. [September](../../data/external/september-1979.json) item 020 corrects the §8.23 cross-reference, 027 changes the §9.16 paragraph letter only and 056 concerns construction, excluded here.

Software invariants only: preserve unit identities and unique locations, derive totals from current occupants, leave state and costs unchanged on rejected choices, and reproduce the same positions, markers, expenditure and penalties on replay with the same inputs and reading. Do not infer opponent visibility from a marker.
