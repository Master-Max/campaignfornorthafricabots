# Watercourse candidate extraction

The [candidate file](../data/features/observations/waterways.jsonl) records 702 wadi,
103 major river and 233 minor river sides. All readings await an independent
source check. Three previously observed wadi sides stay in
[relief.jsonl](../data/features/relief.jsonl). Missing sides are unknown.

## Reproduce

From the repository root run the following commands.

```sh
.venv/bin/python -m campaign.waterways
.venv/bin/python -m unittest tests.test_waterways
```

The [extractor](../ingestion/waterways.py) reads the atlas, native north-up scan
tiles for PDF pages 188–192 and the existing wadi records. The older color
leads and quarantined Nile readings are outside its inputs. Each undirected
pair uses canonical string IDs. The page and scan_id identify the actual
printed panel and the two local addresses, including seam aliases.

## Evidence and limits

The terrain key on [PDF page 188](../source/CampaignNorthAfrica.pdf#page=188)
(displayed points 550, 50 to 1040, 460) shows green wadi bands, pale blue
minor rivers and pale blue major rivers with dark blue banks. Inspect the
source in a neighborhood of both hexes to distinguish a curved channel from
a crossing or a coastline.

The extractor samples 20,648 pairs of neighboring scan centers sharing a
panel. Each strip spans 88 native pixels along the side and 160 across it,
sampled every two pixels. The weaker half determines support. Each half
has 22 transects excluding the midpoint. Light blue must be present near
the edge with limited blue at the far margins. A broad blue band and
saturated cyan ink suggest outlined banks. The printed black grid alone
does not qualify. Green requires a minimum area as well as support on both
halves. The numbers in the notes describe samples, not probabilities.

Source checks included A0205/A0206 (offset wadi), E3825/E3826 (unoutlined
branch), E1829/E1830 (outlined channel under Cairo artwork) and
E4018/E4019 (thin land strip between the mouth and the sea). The named
exceptions in EXCLUDE and READINGS preserve extractor decisions on
vegetation near Locra, lettering, ports, shorelines and obscured banks.
In particular, the rail crossing at E2723/E2823 adds dark blue to a light
branch. At E1828/E1929 the outlined bend runs north of the straight side.
These manual classifications remain candidates.

Blue was screened across all five sheets. Green results on E are withheld
because rail over delta terrain and river margins repeatedly resembled
wadis. The scan method can also miss short terminal segments, strongly
offset curves, sides lacking a shared panel and overprinted features.
Branch junctions, coast transitions and apparent changes of river class
need particular scrutiny. No movement or crossing rule is encoded.
