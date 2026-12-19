# §17 independent source review

At `6316e3a`, I checked all 61 readings and 105 clauses in the [28 entries](../data/evidence/annotations/morale.json) against the [rules on pp. 27–28](../source/CampaignNorthAfrica.pdf#page=27) and [charts on p. 100](../source/CampaignNorthAfrica.pdf#page=100). I accepted 22 entries and requested changes on six. These decisions cover the cited evidence only.

The [at-press addenda on pp. 45–46](../source/CampaignNorthAfrica.pdf#page=45) contain no direct §17 change. The [September scan](september-scan.md) on p. 1, right column, confirms that Rommel can bring final Morale to +4 and that Axis Training Centers train Replacement Points only. The Training Chart gives 3, 6, 1 and 12 Operations Stages for non-Commando infantry, Tank or Recce, Gun and Commando points respectively, and six per Commonwealth Basic Morale point.

## Open decisions

- **§17.1** leaves the replacement for the assigned parent’s rating unspecified after attachment or independent operation.
- **§17.25** leaves the order of mutual Surrender and the §17.26 substitution unclear.
- **§17.33** interrupts Training on any CP expenditure without saying whether completed Stages carry over.
- **§17.4** leaves roll 56 at −4 unassigned. The −2 column prints 42…55 and −3 prints 61…66. The example uses 42. Checking all 26 rows against 36 sequential results each found 935 single matches, this one gap and no overlaps. Neither endpoint was extended.
- **§17.5** prints “lack of ammunition of possessing”. September §15.88 distinguishes assault at −17 from enemy movement adjacent at −26. September §50.12 on p. 2 requires anti-armor or close assault for ammunition surrender. Keep these triggers separate.
- **§17.52** excludes Combat Segment Steps b through f despite “always” in §15.88. September’s automatic surrender clarification leaves voluntary timing unresolved.

The in-memory evidence validation passed. Removing the review decisions reproduces the original annotation values. No gate decision was made.
