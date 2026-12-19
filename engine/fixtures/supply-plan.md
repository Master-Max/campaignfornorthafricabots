# Abstract supply planning and arrivals

Blind cases from [§§32.41–47](../../data/rules/land.md#rule-32-4), [§§32.61–65](../../data/rules/land.md#rule-32-6) and [§64.2–6](../../data/rules/scenarios.md#rule-64-2). Use the printed monthly order. [September 070, 106 and 107](../../data/external/sep1979-crosswalk.json) flag untested abstractions, clarify Axis arrival stages and offer an optional rearrangement of convoy letters. The variant is off here. Counts below are real Supply Units, separate from Replacement Points, Motorization Points and detailed tonnage.

## One die per plan

Use [p. 177 lines 55–220](../../data/charts/text/177.txt) for month ranges, with the [calendar caveats](../../data/ambiguities/calendar.json). Axis uses the **planning month** on [p. 179 §56.4](../../data/charts/text/179.txt), then the letter on [p. 177 §32.46](../../data/charts/text/177.txt). Commonwealth uses the **arrival period** on [p. 142 §32.47](../../data/charts/text/142.txt). Each row is independent. Two results in a row correspond to separate rolls.

| Owner | Plan GT → due GT | Column | d6 | Expected units |
|---|---|---|---|---|
| Axis | 17 → 19, Jan → Feb 1941 | B | 1, 6 | 0, 3 |
| Axis | 19 → 21, Feb 1941 | E | 1, 6 | 1, 4 |
| Axis | 33 → 35, May → Jun 1941 | D | 6 | 3 |
| Axis | 35 → 37, Jun 1941 | G | 1, 6 | 2, 6 |
| Commonwealth | 26 → 30, Mar → Apr 1941 | I | 6 | 3 |
| Commonwealth | 27 → 31, Apr → May 1941 | II | 1, 6 | 2, 4 |
| Commonwealth | 78 → 82, Apr → May 1942 | II | 5 | 4 |
| Commonwealth | 79 → 83, May → Jun 1942 | III | 1, 5, 6 | 3, 6, 7 |

A zero is a completed roll with no cargo. A missing die or face 0 or 7 gives no valid result. Preserve the previous plans and reject a second roll for the same owner and due turn. Replaying a plan uses its original date and die even when a new month begins.

**OCR pending comparison.** The period headings and several numeral 1s are garbled. Check p. 142 lines 29–42, especially III on die 3 (`§`), p. 177 lines 16–19 (A/B on 2, B/C on 3, joined `122` on 4), and p. 179 lines 3–6 (`Jume` and `Cc` in Jul/Sep 1941 and Dec 1942). Reconcile with independent captures before treating these readings as verified.

## Opening and end

- Scenario stocks are separate. Under §32.43 no table arrival is due on the starting turn. For the full campaign, include advance plans for Axis GT 2 and Commonwealth GT 2–4. Beginning-of-GT 1 plans cover GT 3 and GT 5 respectively. For example, 6 on each GT 1 plan gives 3 each, due two turns apart. Missing advance plans are unknown, never automatic zeros. Keep pre-start inputs separate from playable turns.
- The shorter start is GT 26, stage III. Include advance plans for Axis GT 27 and Commonwealth GT 27–29. Account also for GT 26 plans due GT 28 and 30, since the ordinary scheduling window has passed. Treat those plans as setup inputs here. §32.43 allows extra planning without specifying its precise opening procedure. First regular GT 27 plans are due GT 29 and 31.
- Assuming no earlier victory, Commonwealth GT 107 → 111 uses III through game end (6 gives 7). Axis GT 109 → 111 uses Dec 1942 (if `Cc` is C, 6 gives 3). GT 111 ends after stage III. Its January 1943 date is extrapolated. No January letter is needed. Exclude later arrivals and their draws from this exercise, starting with Commonwealth GT 108 and Axis GT 110 plans. §64.2 fixes the end, without prescribing out-of-game rolls.

## Receive once

[§5.2 II.A and III.D–V](../../data/rules/land.md#rule-5-2) give a weekly schedule and repeated arrival phases. The two-turn Commonwealth replacement wording does not change §32.45. Supply has no explicit stage in III.D. Use a host-designated arrival window within the due turn. Neither a later stage nor replay grants another receipt.

- Commonwealth under §32.42, in (Cairo, Alexandria) order, may place 3 only as (3, 0), 4 as (4, 0) or (3, 1), and 6 as (6, 0), (5, 1) or (4, 2). Read each complete group of three as an optional placement once the total exceeds three. Reject excess, short or duplicate placements without consuming a valid choice. Count by turn, never by accumulated city stock.
- Axis availability remains pending convoy assignment and actual arrival. Six require at least two available lanes, for example 3 + 3. Four on one lane exceeds §32.62 even if another lane is empty. No automatic port credit, bombing result, transport or detailed §56.5 capacity calculation follows from the planning die.

## After chart reconciliation

The [comparison at `f5b0500`](../../docs/chart-readings.md#supply-and-convoy-panels-on-pages-142-177-and-179) resolves the OCR warnings above. Both readers agreed on all 111 body positions and the headings. The blind cases above remain as derived.

- [§32.47, p. 142](../../data/chart-readings/p142/a.json) gives Period I through April 1941, II from May 1941 through May 1942 and III from June 1942 through game end. In I–III order, die 3 gives **2, 3, 5**.
- [§32.46, p. 177](../../data/chart-readings/p177/a.json) gives **0, 1** in A/B on die 2 and **1, 1** in B/C on die 3. The joined `122` on die 4 reads **1, 2, 2** in A/B/C.
- [§56.4, p. 179](../../data/chart-readings/p179/a.json) gives **G** for June 1941 and **C** for July and September 1941 and December 1942. Thus the Axis GT 109 plan on die 6 yields **3** due GT 111. The printed `(00.00)` reference in [§32.44](../../data/rules/land.md#rule-32-44) remains unresolved.

The [calendar questions](../../data/ambiguities/calendar.json) concern separate schedules. The four-week count places November I 1940 at GT 7, while p. 143 lists GT 8. [§64.2](../../data/rules/scenarios.md#rule-64-2) fixes the end at GT 111, but the schedules stop at GT 110. January I 1943 remains an extrapolation. Neither final plan requires a January convoy letter.
