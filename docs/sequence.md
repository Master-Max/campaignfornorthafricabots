# Game-turn sequence index

Compact source-derived index for the three printed configurations. This records the order shown in the rulebooks; it does not resolve disputed rules or approve S08. Pages below are one-based PDF pages, with printed page numbers in parentheses. I rendered and inspected the source pages directly with PyMuPDF, including page crops, then compared the outline to §§5, 33 and 48 in `data/rules/{land,air,logistics}.txt`. The scan is the evidence; OCR is a finding aid.

## Configuration at a glance

| Configuration | Printed sequence | Source | What it includes |
|---|---|---|---|
| Land Game | §5.2, stages I–VI | PDF pp. 11–12 (printed pp. 11–12) | Land rules; no Air or Logistics rules. |
| Land/Air Game | §33.0, stages I–VIII | PDF pp. 50–51 (printed pp. 3–4 of Air booklet) | Land and Air; no Logistics rules. |
| Logistics Game | §48.0, stages I–IX | PDF pp. 66–67 (printed pp. 19–20 of Air & Logistics booklet) | Land and Logistics; Air-marked portions apply only when playing the Air Game. |

Within operations stages the player who has the initiative chooses whether to be Player A or B for that stage. Player A is the phasing/first player for the listed actions; the other player is B. The outlines explicitly give B a later set of actions, with the extent of that set differing by configuration.

## Land Game — §5.2

### I. Initiative Determination Stage

Determine initiative for the coming Game-Turn; this identifies who will be A and B within an Operations Stage.

### II. Naval Convoy Stage

- **A. Naval Convoy Schedule Phase:** Axis plans cargoes and routes, and plans future replacement arrivals. Commonwealth consults its production table and plans replacement arrivals two turns hence.
- **B. Tactical Shipping Phase:** Both players plan cargo transport between African ports. Axis coastal ships use counters; Allied coastal shipping is represented by port capacity.

### III. First Operations Stage

- **A. Initiative Declaration Phase:** Initiative winner chooses A or B for this Operations Stage.
- **B. Weather Determination Phase:** Initiative player rolls weather.
- **C. Organization Phase:** segments may be done in any order:
  1. Reorganization.
  2. Construction: completion, then initiation/continuation. Completed work frees units to move; units starting/continuing work cannot voluntarily move for the rest of the stage (Reaction exception).
  3. Training: completion, then initiation/continuation. Starting/continuing units cannot voluntarily move for the rest of the stage (Reaction exception).
- **D. Naval Convoy Arrival Phase:** scheduled reinforcements, replacements and ammunition arrive.
- **E. Commonwealth Fleet Phase:** Commonwealth fleet assignment, then fleet repair.
- **F. Reserve Designation Phase:** A designates reserves.
- **G. Movement and Combat Phase:** A may repeat the complete four-segment sequence as desired within continual-movement restrictions; every repetition includes all four:
  1. Movement (B may react where allowed).
  2. Breakdown determination (both sides).
  3. Combat, in order: position determination (both players); secret barrage plotting and resolution (both); B's retreat before assault option; secret force assignment (both), with A determining probes and withheld strength; simultaneous anti-armor; close assaults in A's chosen order, with probes announced after each.
  4. Reserve release by A.
- **H. Truck Convoy Movement Phase:** A may move second- and third-line unattached trucks, POWs and guards.
- **J. Commonwealth Rail Movement Phase:** if A is Commonwealth, it may move units and/or supplies by rail.
- **K. Repair Phase:** towing, then maintenance/repair of eligible vehicles not towed in this phase.
- **L. Patrol Phase:** if the phasing player has not assaulted, it may use patrols for reconnaissance.

After A's set, B undertakes phases **F through L**, substituting B for A. (The printed lettering skips I.)

### IV. Second Operations Stage; V. Third Operations Stage

Both players repeat all facets of the First Operations Stage in each stage.

### VI. End of Game-Turn

End the turn.

## Land/Air Game — §33.0

The sequence labels this the **Land/Air Game-Turn**. It says Logistics rules may be omitted. The operational sequence otherwise tracks §5, with the following Air additions and differences.

### I. Initiative Determination Stage

Determine initiative and A/B for Operations Stages.

### II. Strategic Air Planning Stage

- **A. Designation Phase:** assign aircraft to Land Support or Strategic missions.
- **B. Axis Malta Availability Determination Phase:** Axis determines abstract North African air support for Malta raids.
- **C. Strategic Mission Assignment Phase:** Axis assigns Malta raids or convoy protection; Commonwealth assigns naval reconnaissance or Bombing Reserve.
- **D. Malta Raid Phase:** Axis resolves flak suppression, anti-aircraft fire and bombing against Maltese air facilities. Commonwealth warships at Valetta may only be attacked by Land Support missions.

### III. Naval Convoy Stage

- **A. Naval Convoy Schedule Phase:** Axis determines available tonnage and plans cargoes/routes.
- **B. Convoy Resolution Phase:**
  1. Allied strategic convoy reconnaissance.
  2. Assign convoy-lane missions: Axis protection aircraft to CAP; Commonwealth Bombing Reserve to CAP, flak suppression or convoy bombing.
  3. Resolve air-to-air combat, flak suppression, anti-aircraft fire and convoy bombing.

### IV. First Operations Stage

- **A. Initiative Declaration; B. Weather Determination.** Weather adjustments include unusual-weather fuel/water evaporation.
- **C. Organization Phase:** segments may be done in any order:
  1. Reorganization.
  2. Construction: completion, then initiation/continuation.
  3. Training: completion, then initiation/continuation.
  4. Supply distribution (including truck loading/unloading).
  5. Tactical shipping between African ports.
- **D. Naval Convoy Arrival Phase:** land/air reinforcements, replacements and supplies arrive; future replacement planning is assigned as printed to the phasing player/monthly Commonwealth procedure.
- **E. Commonwealth Fleet Phase:** fleet assignment, then fleet repair.
- **F. Land Support Air Phase:** only Land Support aircraft; in order: mission assignment; mission deployment; air-to-air combat (including scramble/interception and possible aborts); flak; mission completion (abort may also occur); return to base; tactical maintenance for the next Operations Stage.
- **G. Reserve Designation Phase:** A designates reserves.
- **H. Movement and Combat Phase:** A may repeat the complete four-segment sequence, within continual-movement restrictions:
  1. Movement (B may react where permitted).
  2. Breakdown determination (both sides).
  3. Combat, in order: position determination; secret barrage plotting/resolution; B may retreat before assault; secret force assignment (A chooses probes and withheld strength); simultaneous anti-armor; close assaults in A's chosen order, with probes announced after each.
  4. Reserve release by A.
- **J. Truck Convoy Movement:** A may move second-/third-line unattached trucks, replacement points, POWs and guards.
- **K. Commonwealth Rail Movement:** if A is Commonwealth, move units/supplies by rail; otherwise omit.
- **L. Repair:** towing, then maintenance of eligible vehicles not towed.
- **M. Patrol:** if the phasing player has not engaged in assault, it may patrol for reconnaissance.

Then repeat **G, H, J, K, L and M** for B, replacing A with B. Thus the Land Support Air Phase (F) is not repeated for B in this instruction. The printed lettering skips I.

### V. Second Operations Stage; VI. Third Operations Stage

Both players repeat all facets of the First Operations Stage for each stage.

### VII. Strategic Air Recovery Stage

- **A. Return to Base:** surviving aircraft from Stage II missions return if possible.
- **B. Aircraft Maintenance:** both players may ready aircraft that flew Strategic Air missions.

### VIII. End of Game-Turn

End the turn.

## Logistics Game — §48.0

This outline can be used with Land and Logistics while omitting Air. Every part marked “Air Game Only” is conditional on also playing Air.

### I. Initiative Determination Phase

Determine initiative and A/B for Operations Stages.

### II. Strategic Air Planning Stage (Air Game Only)

- **A. Designation; B. Axis Malta Availability Determination; C. Strategic Mission Assignment; D. Malta Raid:** same order and responsibilities as §33.0.

### III. Naval Convoy Stage

- **A. Naval Convoy Schedule Phase:** Axis determines available tonnage, then plans cargoes/routes.
- **B. Convoy Resolution Phase:** segments 1 and 2 are marked Air Game Only; the printed outline also lists **3. Convoy Bombing Segment** for combat, flak suppression, anti-aircraft and convoy bombing.

### IV. Stores Expenditure Stage

Both players distribute and expend stores to eligible units; note units missing required stores and adjust fuel/water levels for spillage or evaporation.

### V. First Operations Stage

- **A. Initiative Declaration; B. Weather Determination.** Weather adjustments include hot-weather evaporation.
- **C. Organization Phase:** segments may be done in any order:
  1. Water distribution.
  2. Reorganization.
  3. Attrition for inadequate water/stores.
  4. Construction: completion, then initiation/continuation.
  5. Training: completion, then initiation/continuation.
  6. Supply distribution, including truck loading/unloading.
  7. Tactical shipping.
- **D. Naval Convoy Arrival Phase:** reinforcements, replacements and supplies arrive; future replacement planning as described in §48.
- **E. Commonwealth Fleet Phase:** fleet assignment, then fleet repair.
- **F. Land Support Air Phase (Air Game Only):** mission assignment; deployment; air-to-air combat; flak; mission completion; return to base; tactical maintenance.
- **G. Reserve Designation Phase:** A designates reserves.
- **H. Movement and Combat Phase:** A may repeat the entire four-segment sequence within continual-movement restrictions:
  1. Movement (the printed text says non-phasing Player “A” may react; this differs from the “B” wording in §§5 and 33 and is retained here as a source discrepancy).
  2. Breakdown determination.
  3. Combat, in order: position determination; secret barrage plotting/resolution; B may retreat before assault; secret force assignment (A chooses probes and withheld strength); simultaneous anti-armor; close assaults in A's chosen order, with probes announced after each.
  4. Reserve release by A.
- **J. Truck Convoy Movement:** A may move second-/third-line unattached trucks, POWs and guards.
- **K. Commonwealth Movement Phase:** if A is Commonwealth, rail movement may move land units/supplies; otherwise omit.
- **L. Repair:** towing, then maintenance of eligible vehicles not towed.
- **M. Patrol:** if there has been no combat in the current Operations Stage, the phasing player may patrol for reconnaissance.

Then repeat **G, H, J, K, L and M** for B, replacing A with B. The Land Support Air Phase (F) is not repeated for B in this instruction. The printed lettering skips I.

### VI. Second Operations Stage; VII. Third Operations Stage

Both players repeat all facets of the First Operations Stage for each stage.

### VIII. Strategic Air Recovery Stage (Air Game Only)

- **A. Return to Base:** surviving aircraft from Stage II missions return if possible.
- **B. Aircraft Maintenance:** both players attempt to ready aircraft that flew in the Strategic Air Stage.

### IX. End of Game-Turn

End the turn.

## Source comparison notes

- The printed scans were read independently of the OCR, at PDF pp. 11–12, 50–51 and 66–67. They are not searchable text layers (`get_text()` returned empty); page images were rendered and cropped for direct reading.
- **PDF p. 66, §48:** the scan has a distinct `III. NAVAL CONVOY STAGE` heading after the Malta Raid paragraph. In the extracted text the heading appears inline after that paragraph (`... Missions.) Ill. NAVAL CONVOY STAGE`), which can make stage III look attached to the Malta phase. The scan's numbering and layout show it is a separate stage.
- **PDF p. 66, §48, phase K:** the scan prints “Commonwealth Movement Phase,” while §§5.2 and 33.0 print “Commonwealth Rail Movement Phase.” §48's own description specifies rail movement and cites Case 8.9. Retain the printed title difference; do not normalize it away.
- **PDF p. 66, §48, reaction wording:** the scan prints non-phasing Player “A” may react in Movement, unlike “B” in the land and air outlines. This conflict requires review; this index preserves the printed reading without deciding whether it is intentional.
- **Printed lettering:** the operations phase labels jump from H to J (and in the Land Game G to H then J), with no I. This index preserves the source labels rather than inserting a phase.
- **Scope limits:** the printed §48 outline says convoy-resolution segments 1 and 2 are Air Game Only but lists segment 3 without that qualifier; §33 labels all three as convoy-resolution segments. The conditional scope of segment 3 in Land+Logistics play is not silently inferred here.
- Replacement timing descriptions differ between configurations and are not reconciled here: §5 says Commonwealth plans two turns hence during the convoy schedule; §33 says one month hence in the first arrival phase of each month; §48 says two months hence in that monthly arrival phase. These are sequence-text readings, not an adjudication.

## Review status

Source comparison complete for the listed sequence pages and extracted sections. This is a focused reference, not an independent gate acceptance, interpretation ruling, or approval of S08. Keep the source scans and any competing readings available for the independent reviewer.
