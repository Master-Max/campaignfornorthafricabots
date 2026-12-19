# One Clear move and stop

Each row starts fresh with one eligible non-HQ tank TOE point, BAR 0, normal weather, 15 CP, rate 4, 12 onboard Fuel only, 0 BP, no previous check. Take one prefix from `B1219` through `B1220`, `B1221`, `B1222`, `B1223`, `B1224`, `B1225`, back to `B1224`. Assume adjacent Clear entries without roads, enemy or other effects. Count every re-entry. Resource pairs are spent/left at arrival.

| Entries | CP | Fuel (groups) | Fuel (proportional) | BP | Column |
|---:|---:|---:|---:|---:|---:|
| 1 | 2/13 | 4/8 | 1.6/10.4 | 4 | 4–10 |
| 2 | 4/11 | 4/8 | 3.2/8.8 | 8 | 4–10 |
| 3 | 6/9 | 8/4 | 4.8/7.2 | 12 | 11–20 |
| 4 | 8/7 | 8/4 | 6.4/5.6 | 16 | 11–20 |
| 5 | 10/5 | 8/4 | 8/4 | 20 | 11–20 |
| 6 | 12/3 | 12/0 | 9.6/2.4 | 24 | 21–30 |
| 7 | 14/1 | 12/0 | 11.2/0.8 | 28 | 21–30 |

**Printed evidence** in `source/CampaignNorthAfrica.pdf` (PDF pages). Each entry costs 2 motorized CP and 4 BP (pp. 13–14, 70, §§8.0, 8.13, 8.37). HQ points are exempt (p. 45, §21.11 addition). Check once at the stop above 3 BP, retaining stage BP (pp. 32–34, §§21.21–27). Use sequential d6 faces per §§21.31, 21.34 and p. 102 §21.38 despite the general rule saying to add them. Only digits 1–6 qualify.

| BP | 0% safe | 10% safe for singleton | 25% broken | 33% broken | 50% broken |
|---|---|---|---|---|---|
| 4–10 | 11–42 | 43–64 | 65 | 66 | — |
| 11–20 | 11–32 | 33–62 | 63–64 | 65 | 66 |
| 21–30 | 11–26 | 31–55 | 56–62 | 63–65 | 66 |

Ignore exactly 10% here. Round positive applicable fractions up (§21.35). Safe leaves one operational. Breakdown leaves zero operational and one marked broken at the stop, with no usable CP or combat ability (§§21.41–44). No destruction or refund.

**Provisional fuel choice.** Debit once at origin before moving (p. 67, §§49.13–16). Groups use 4 × ceil(total movement CP / 5), matching the printed 12 CP example. The alternative extends p. 106 §49.19's fractional cells at 0.8 per CP. Keep the disagreement open.

**Engineering expectations.** Reject eight entries (return to `B1223`, 16 CP, 16 grouped or 12.8 proportional Fuel), a skipped hex or a stationary step atomically. No dice, partial move or resource changes. Duplicate order ID has no additional effect or draw. Fuel alone fails at eight under either reading. The fixture excludes overexertion (§§6.21, 8.16 allow exceeding CPA). Replay from the same start must reproduce order identity, path, disposition, debits and balances, stop, BP and column, ordered faces and draw count, raw percentage, singleton result and final operational/marked state.
