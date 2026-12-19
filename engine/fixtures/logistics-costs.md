# Logistics and airfield reference vectors

Use full logistics, normal weather unless specified, legal participants and no unlisted supply. Reset between cases. Reject means the requested action cannot complete as stated. Compare balances before retrying with a smaller legal action. This is a review convention, not a rule for undoing completed actions.

Sources are extracted sections in `data/rulebook/rulebook.md`, including the at-press addenda, and chart rows in `data/chart-readings/pNNN/{a,b}.json`. Suffixes Snnn identify `sep1979-nnn` in `data/external/sep1979-crosswalk.json`. Apply those corrections where indicated. Keep alternatives below separate.

## Fuel

- **F1** Two rate-4 tank TOE points, CPA 20 each, have 15 fuel total at origin. Capacity per point is 20 × 4/5 = 16. Reject 10 movement CP for both (2 × 2 × 4 = 16). One additional fuel in a second-line convoy is unavailable until off-loaded. Off-load it, move both, finish with zero. Combat CP alone cost zero fuel. §§49.13–16, chart 49.19 p106, S097–098.
- **F2** One truck carrying 3 fuel, empty tank, moves 10 CP. Pay 2 × 1 from its own load, leaving 1. Another unit cannot draw that cargo directly. §§49.16, 49.18, S096.
- **F3** Commonwealth dump 100 at Stores Expenditure, last August 1941 turn → lose 9, retain 91. Reset to 100 in September → lose 6, retain 94. Axis dump 99 → lose floor(5.94) = 5, retain 94. Convoy at sea 100 → 100. §49.3.
- **F4** Axis dump 1,000 → 940 after Stores. Hot weather determined next → immediately deduct 47, retain 893. Separately, 40 cargo fuel in a truck → 38 while 20 in its own operating tank stays 20 under §29.34. §49.3 alone says all locations. Use the specific hot-weather exception here. Fractional hot losses lack an explicit separate rounding instruction.

## Ammunition

- **A1** Four German 150 mm gun TOE, 12 ammo in same-hex dump. Reject all four (16). Fire three for 3 × 4 = 12 regardless of barrage strength applied. Finish at zero immediately. Reject another shot even with 4 on a third-line convoy until off-loaded. §§50.14–17, chart 50.2 p108, played rows.
- **A2** One tank TOE with 2 ammo can pay defensive close assault (2 → 0), cannot instead pay anti-armor (3). One ordinary infantry TOE defending pays its last 1 → 0 (S101). Reject retaining the ammunition while applying the strength. A gun TOE firing AA at one target group pays 2, so 3 leaves 1, insufficient for a second group. §§50.12–14, chart 50.2 p108.
- **A3** Start unarmed and alone, with no accessible ammo. No ZOC. Enemy ZOC or barrage alone does not force surrender (S100 supersedes §50.12). If close assaulted while still empty, surrender (§15.15). Do not retroactively cancel a paid attack.
- **A4** Capture 10 ammo → ceil(10/3) = 4 usable. Recapture untouched remainder → ceil(4/3) = 2. §50.16.

## Ports

- **P1** Benghazi at efficiency 1/3, unused this OpStage. Limit ceil(2,500/3) = 834 tons. Unload 200 ammo, 32 stores, 4 fuel and 3 water → 800 + 32 + 4/8 + 3/6 = 833 tons. Load 8 fuel from existing stock → 834 combined. Reject one more fuel (834⅛). Keep weights exact through summation. §§55.13–16, 56.23, charts 54.5 and 55.3 p110, S104. Test one stage only given §55.16's turn wording.
- **P2** Bardia full efficiency, no traffic. Receive one zero-stacking unit. Reject a second or one positive stacking point. Outbound limit remains 1 stacking point. Chart 55.3 ‡, S104. At fully restored Tobruk one inbound unscheduled stacking point cuts 1,700 to 1,530 tons under S067. Outbound alone or scheduled reinforcement leaves 1,700. S067 overrides the chart independence note and §30.57's older percentage. Its example says turn, general rule says stage. §§55.15, 55.25.
- **P3** Occupied Benghazi 3/3, engineer battalion present at Construction, 25 ammo and 9 stores. Reject blocking. Add 1 store → pay 25 and 10, both zero, level 2. No second reduction that stage or automatic recovery of blockage. At Tobruk require 50 and 25 instead. §§55.18, 55.21–26.
- **P4** Inactive Bizerta before eligibility stays closed. Once eligible, two-dice sum 11 leaves closed, next turn 12 opens immediately and permanently. §55.17 says June 1, 1941, chart 55.3 * says turn 35. Do not assume those labels coincide without calendar evidence.

## Air facilities

- **C1** On-map field level 3 after bombing, six SGSUs present. Keep all six, reject a seventh. Ready three distinct squadrons, reject a fourth. At zero the field is destroyed. Separately at level 6 after six squadrons land in the stage, divert an emergency seventh. Count squadrons, not planes or counters for grounded aircraft. §§34.72, 36.12–16, S071.
- **C2** Level 6, no SGSU → no refueling. With one supplied Italian SGSU, refuel 12 planes (9 + 3) in one stage, reject plane 13. Dispatch at most 9 from its squadron, even if all reserves prepared. A visiting plane's refit roll 3 becomes 4. §§35.17, 35.23, 35.26, 37.24, 38.23, 38.33, chart 35.23 p105.
- **C3** One SGSU with 1 store, 2 fuel, 2 water at turn start pays 1 store once and 1 fuel plus 1 water each of two stages → all zero. Without resupply in stage three it cannot repair. Aircraft costs separate. §§35.14, 36.17.
- **C4** Empty strip accepts one land squadron, rejects a second. During upgrade accept none. Flying boats require a basin (three squadrons) or alighting area (one). Reject a land fighter at either. §§36.2–4, addendum 24.79.

## Disputed inputs

- **D1** One rate-4 tank TOE with 1 fuel, move 1 CP. §49.13 rounds the group up to 4 fuel, rejecting movement. Chart 49.19 p106 row 1 charges 0.8, leaving 0.2. S097 does not resolve this. For 12 CP the prose example charges 12 versus 9.6 if composing chart rows 10 + 2.
- **D2** Commonwealth squadron with 12 flying, one ready reserve. June 1941 reject a thirteenth (12/4 per S072 replacing 15/5). July–December 1941 accept under §35.23's July increase to 18/6, reject under chart 35.23 p105's 1940–41 row. January 1942 accept under both. S072 corrects initial capacity without naming the transition date.
