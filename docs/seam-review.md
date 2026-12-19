# S04 seam review: incomplete source check

Input revision `c81865cb62854b1aa1c64d3451c49102ffb405af`. The original PDF is the source; this is not an acceptance or an independent review of the atlas.

The original p. 7 §4.1 text says to overlay the 01xx hexrow of a section on the 39xx hexrow of the preceding section, and shows A–E west to east. The original p. 72 note beneath chart 37.42 says corresponding numbers on adjacent sections are 33 hexes apart, with D4102 and C4102/E4102 as examples. These are distinct printed statements; their conflict has not been adjudicated by this check. Page 7 describes which physical sheet overlays another, not which identifier the data must designate canonical.

The existing `data/map/stitch.json` has 91 proposed odd-row aliases: A/B 28, B/C 25, C/D 21 and D/E 17. Its convention maps western xx34 to eastern xx01. These are **record counts, not printed IDs verified**. The exact list of seam IDs directly checked in this pass is empty: **0 IDs**, across **0 of 4 joins**. Neither printable double coverage nor clipping, parity, spacing or individual ownership has been established from the edge crops in this pass. All such marks remain unknown, not absent. The complete scan-edge pass and a separate reader remain required before S04 can be accepted.
