# Extracting printed map features

Use classical vision to **search every cell and shared side**, then have independent readers resolve ownership, line types, overprints and disagreements against the print. Keep a blind sample of complete neighborhoods for measuring omissions. Three deliberately different crops support this workflow as a pilot. They cannot establish board accuracy, review savings or a winning method.

## Blind reading

I viewed the source crops and printed key before the labels. Directions here refer to the displayed image. These are visual hypotheses, including uncertain ones.

* **C4807** — blue coast with land and blue city blocks under the AXIS training figures. Pale anchor at the top vertex, owner unclear. Paired road enters from left and bends down through lower left. Blue bars farther down may mark unfinished railroad. Ochre edge bands along the left and lower edges need a ridge vs slope check. Dark escarpments west and northwest.
* **E1829** — river bends around a city, with delta west. Training figures obscure a crowded junction. A paired road curves from lower left to upper right. A second runs right across water. Teal crossbars from the left bend south or meet another branch. Unclear which segments connect and which edges the river follows.
* **A0106** — rock/gravel loops throughout the visible grid. A green wadi runs along the upper right and right edges of the center cell and ends near the lower right vertex. Blank paper below the jagged grid boundary is outside the map.

## What the color tests show

[The probe](tools/map_crop_probe.py) uses 598 × 566 source images, a 3 × 3 box blur and signed RGB differences. The thresholds and chips were chosen looking at these same scans. All numbers below describe ink in the selected windows.

| Test | Observed result | Implication |
|---|---|---|
| Blue, B − R > 20 | 25/25 pixels each on C sea, E river, E city block and C rail, 24/25 on E rail over delta | Blue identifies several layers at once. |
| B − R > 50 and B > 180 | Sea and river still 25/25, city 0/25, C rail 16/25, E rail 0/25 | A brightness cut drops genuine rail ink unevenly. |
| Nearest mean RGB among five key swatches | C sea matched river, E river matched sea. E city and C rail matched their symbols. E rail and A east wadi matched city. A northeast wadi matched wadi. | The two water swatches are only 4.6 RGB units apart. Treat the key as a shape guide. Sample local inks over multiple backgrounds. |
| Olive, G − R > 7 and G − B > 16 | A0106 E and NE side strips were 36.1% and 60.5% olive. The other 16 strips peaked at 10.1% on E1829 W, where rail crosses. | A broad band along a side separates these examples even though 12/25 pixels on the E rail chip passed. |
| Count enclosed non-yellow islands in 80 px disks | A0105–07 had 13, 15 and 11, respectively. C and E middle rows had zero each. Blank paper below A had zero. | Repeated small outlines are a useful rock/gravel cue. Blank paper still needs a map footprint mask. |

Each chip is 5 × 5 px, compared by Euclidean distance to 3 × 3 key means. Side strips extend ±38 px along the side and ±27 px across, centered 94 px from (299, 283). Shifting this geometry by −5, 0 or +5 px on each axis kept both A wadi strips above 34%, while spill onto NW rose to 15.1%. These are sensitivity checks. The key, paper, scan and overprint vary, and the pixels in one stroke are correlated.

## Where to spend review time

Compared after the blind read, the **079b287** review packets precede the new waterway and relief-band outputs. Their records are provisional. A0106 agrees on E to A0107 and NE to A0206. C4807 assigns the port to the city, which the anchor position alone left uncertain. The C sketch omits visible ochre bands. E1829's sketch omits the blue channel, and the SW and NE route candidates say track where I see paired lines. Recheck those two crossings over a longer run before deciding. These comparisons illustrate gaps in both methods. A reader can recognize a junction yet fail to enumerate its sides, and a reconstruction can look connected while losing a layer or changing its type.

| Layer | Scalable first pass | Send for source review |
|---|---|---|
| Geometry | Fit the lattice locally to grid intersections. Check residuals against withheld intersections and printed IDs. Clip to the actual footprint and reconcile sheet overlaps. | Drift, partial cells, seams, uncertain IDs. Preserve leading zeros. |
| Area terrain | Estimate paper and ink per sheet from reviewed patches. Compare simple rules against a calibrated classifier using Lab histograms, coverage, enclosed loops and texture in eroded interiors. | Mixed coast, sparse textures, overprinted or unsampled classes. Keep separate evidence for area and symbols. |
| Hydrography and relief | Trace runs parallel to each side. Measure width, continuity and bank outlines. Follow the water region beyond one cell to separate sea from channel. Compare color, stipple and width on either flank of the grid line. | Forks, shore mouths, river size, ridge vs slope and which flank carries relief. Preserve both flank readings until resolved. |
| Routes | Trace strokes across sides into both interiors. Test paired lines, dash periods and perpendicular ties along curved paths over several cells. Allow road and rail together. | Crossings vs junctions, broken print vs unfinished lines, double lines under type or training figures. Never fill a gap solely to complete a network. |
| Points and names | Match scaled glyph shapes, clusters of blocks, circular anchors and repeated figures. Read text separately. Keep overlapping detections for different symbols. | Offset anchors, small dots, owner, spelling, clipped names and rare symbols. |

In these displayed crops E is right, then SE, SW, W, NW, NE clockwise. Obtain neighbors from registration. Store a shared side once by ordered string IDs, with the original direction, reverse direction and marked flank attached. Reverse flank orientation when reversing endpoints. Distinguish **along** a side from **across** it. Retain source location, spans, scores, alternatives and review state. A missing record means unknown.

## Test before scaling

1. Freeze calibration areas separately from whole held-out geographic blocks, including different sheets. Keep adjacent views and overlapping scans together. Sample blocks randomly within sheet, density and seam strata. Add a separate challenge set of rare symbols and crowded junctions. Record inclusion probabilities.
2. Compare fixed thresholds, calibrated vision, direct agent labeling and assisted review on identical held-out source windows. Give direct readers the key, registered IDs and a checklist of all layers and six sides. Have two separate readers inventory the full sample blind to all predictions, including apparently empty locations. Adjudicate disagreements from print and retain unresolved cases. Use distinct readers for assisted and blind arms.
3. Count exact cell and symbol matches, canonical side and type matches, flank errors and route connectivity separately. Report per-class precision TP/(TP+FP), recall TP/(TP+FN), abstentions, unresolved counts, review minutes and compute per block. Include missed positives among abstentions in end-to-end recall. Weight estimates for sampling and bootstrap whole blocks for uncertainty. Report rare challenges separately. With few independent positive blocks, collect more before claiming high recall.
4. Prefer recall for candidate search. A missed waterway may go unseen, while false candidates cost inspection time. Require stronger evidence before accepting a link, since one spurious crossing can join separate networks. Calibrate cutoffs against observed error costs and review capacity. Audit random negatives even after tuning.
5. Compare reconstructed and independently transcribed layers using the same IDs and geometry. Toggle fills, points, side bands, route crossings and text over the scan. Highlight missing, extra, wrong-type and wrong-side records separately. Check components, forks, breaks and seam duplicates. Compare anchor offsets and path spans where recorded. A symbolic redraw intentionally changes fonts, texture and alignment, so raw pixel difference is a poor acceptance score.

## Reproduce

From the repository root, regenerate each temporary input with `python -m campaign.map_review HEX --radius 1 --export build/check-HEX` using the project interpreter. The historical sketch comparisons refer to the snapshot above. The probe reads only the source crops and the printed key on PDF page index 187, displayed clip (556, 80, 1040, 446), rendered at 2× and rotated 90° clockwise.

```sh
for hex in C4807 E1829 A0106
do
    .venv/bin/python -m campaign.map_review "$hex" --radius 1 --export "build/check-$hex"
done
.venv/bin/python ingestion/tools/map_crop_probe.py
```
