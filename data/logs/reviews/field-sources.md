# S07 independent review of field lookup

2026-12-19 · Input `d6d964a` · Assisted comparison. I found no missing, duplicate or mistyped catalog field and no blocking lookup defect in the cases examined. One earlier rule citation needs correction when reading the vehicle review. S07 and G1 remain open.

## Coverage and behavior

I independently expanded the grouped IDs using Cartesian products of inclusive ranges and queried each [catalog](../forms.json) ID through `campaign.logs.source`. All 13 form totals and 2,584 individual results matched their families and catalog types, including shared TOE families. Of these, 2,332 are text and 252 are checks. The [squadron](air.md) Fuel and Ready pair accounts for every check across three 24-row and three 18-row blocks. The last lower Ready mark is `sgsu_06.18.ready`.

All 12 tests in `tests.test_log_sources` and `tests.test_logs` passed, including reference existence, isolated lookup, duplicate and malformed ranges, catalog mismatch and paper Notes versus digital annotations. Separate CLI probes for `../forms`, squadron row 19 in block 04, mission base 26, POW `markers.1.origin` and brigade `note` each exited 2 with an error and empty stdout.

## Source findings

I compared the [p. 180](../../../source/CampaignNorthAfrica.pdf#page=180) and [p. 181](../../../source/CampaignNorthAfrica.pdf#page=181) panels with the six earlier layout reports and sampled the following interpretations.

- [Vehicles](vehicles.md) and [supplies](supplies.md) distinguish three cargo lines per truck row from dump quantities. `cargo.03.fuel` belongs to row 01 under “Trucks with”. Its unit remains unknown. The dump explicitly prints Fuel Pts.
- [Air](air.md) correctly separates the 625 Base of Origin cells from the unruled Target Hex strip. The 25 target positions are catalog divisions. [Land units](land-units.md) distinguish infantry equation results from component boxes. [POW](convoy-pow.md) places Unit(s) of Origin under Guards in both tables.
- [Field Commander](field-commander.md) prints Breakdown Points where [§4.52](../../../source/CampaignNorthAfrica.pdf#page=10) describes Barrage. The lookup preserves the conflict, both approximate Stores labels and the unnamed left space.
- [Page 34](../../../source/CampaignNorthAfrica.pdf#page=34) places breakdown recording in §21.42 and eligibility and control in §22.11. **§22.12** gives the phasing player’s Repair Phase each Operations Stage. The mapping correctly flags the earlier vehicle report’s attribution to §22.11. The [p. 45 addendum](../../../source/CampaignNorthAfrica.pdf#page=45) to §21.63 requires another marker and a sheet adjustment for partial towing. The blank upper line on panel 111 has no established purpose.
- §4.51 groups forms for presentation. The p. 45 limited-intelligence addendum protects marker contents and truck details, limits Patrol disclosures and distinguishes aircraft makes from pilot ratings. These are disclosure examples. Field permissions, authoritative copy, handoff, general deadline and retention remain unset. Digital notes can appear in review and rendering.

This checks catalog coverage exhaustively and printed meaning by sample. It relies on prior reports for detailed geometry. Anchor and September crosswalk membership establish traceability only. I did not independently verify every rule, later correction, quantity or access exception.
