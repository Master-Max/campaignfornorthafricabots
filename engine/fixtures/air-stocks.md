# §64.3 opening air supplies

GT1 Stage 1, before expenditure. Points are **ammo / fuel / stores / water**.
The additional pools are Axis **1200/850/100/100** (§60.34) and Commonwealth
**200/250/50/0** (§60.44). Zero for omitted water means no points granted
by that listing. Keep movable dumps elsewhere for these examples.

## Two successive allocations per side

Each side starts with its whole pool left. The partial row is an intermediate
choice. The full row spends the balance at a second site, leaving the first
site unchanged. Stocks include fixed supplies exactly once (§59.52).

| Side and stage | Facility (§60.5) | Before | Add | Pool left | Single dump after |
|---|---|---|---|---|---|
| Commonwealth partial | Mersa Matruh airfield `D3714` | 1000/3000/4000/0 | 80/150/0/0 | 120/100/50/0 | 1080/3150/4000/0 |
| Commonwealth full | Sidi Barrani strip `C4131` | 250/500/100/0 | 120/100/50/0 | 0/0/0/0 | 370/600/150/0 |
| Axis partial | El Adem airfield `C4507` | 0/0/0/0 | 700/350/60/25 | 500/500/40/75 | 700/350/60/25 |
| Axis full | Barce airfield `B5504` | 0/0/0/0 | 500/500/40/75 | 0/0/0/0 | 500/500/40/75 |

## Eligibility and limits

- Use controlled on-map facilities (Egypt Commonwealth, Libya Italian).
  §60.44 includes strips. §60.34 says “airfields”, but §36.2 treats strips
  exactly as airfields except for squadron capacity. On that reading Tobruk
  strip `C4807` also qualifies for Axis supply. A strict §60.5 heading
  reading excludes it. The Axis split above works either way.
- Reject enemy sites, ordinary dumps without facilities, and off-map sites
  (§59.52), including Abu Seier even though its reference `E(3433)` has
  a corresponding grid address. §36.5 maintenance supplies are separate.
  An extra point beyond any remaining category cannot be allocated.
  Invalid choices leave both stocks and balance unchanged.
- Every facility has a dump even if empty. A real dump there merges, a dummy
  there is forbidden (§§59.52–53, 54.11–15). Local SGSUs may use the stock.
  §36.17 restricts land use to player-declared emergencies. Whether that
  covers the entire merged dump or only its air contribution remains disputed.
- **Capacity unresolved.** §54.13 points to the chart printed §54.12
  (p. 109). Village allows 3000 stores, other terrain 1000, major city
  unlimited. §60.44 already gives Matruh 4000. Its map point is
  `village_bir`, with no confirmed major-city classification. Preserve the
  printed stock for arithmetic. No setup exception or overflow remedy was
  found. The example adds no stores there and does not settle capacity.

Both sides can read printed grants and inspect map counters. Only the owning
side knows its chosen split, remaining balance and resulting ledger. Keep
enemy dummy identity hidden until revelation (§§3.61–62 addenda, 54.12).

Source checks include the corrected scenario text (pp. 77–79), September
1979 index (no matching supply amendment), p. 109 chart reading A, and
`data/features/points.jsonl` lines 55, 101, 109, 113 and 132. Match §60.44
“Baranni” to §60.5 “Barrani” by hex. §60.5 supplies the facility types.
