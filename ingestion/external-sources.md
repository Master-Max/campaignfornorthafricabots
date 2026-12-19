# External sources for the 1979 SPI edition

Checked 2026-12-19. The [registry](../data/external/sources.json) records URLs, revisions, file digests, access and reuse limits. These are comparison leads. The [September index](september-1979.md) and [pinned map comparison](../docs/living-map.md) are stored separately. Neither changes the underlying scan readings or grants approval. Keep the [original scan](../source/CampaignNorthAfrica.pdf), at-press addenda, later errata and community judgments separate.

## Later publisher corrections

The [follow-up search](source-followup.md) located a [scan of the printed September addenda](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf) with the three Italian organization tables. Use the [column guide](source-followup.md#locate-the-119-indexed-items) to compare it to the searchable copy below. Their page numbers differ.

The [September 1979 errata](https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf) is a different document from the [at-press addenda on pp. 45–46](../source/CampaignNorthAfrica.pdf#page=45). The four-page copy is searchable. Its metadata identifies a 2015 Word conversion by Russell Gifford. Compare this transcription to a printed errata sheet before accepting exact readings. Page numbers in this table refer to that four-page PDF.

| Page | Check | Consequence for the queue |
|---|---|---|
| 1 | Map D, 2228/2328 | An escarpment is specified. Preserve the original side reading separately. The notice does not specify the higher side. |
| 1 | §4.43a | Check missing entries at 28/2 and 64/2 and the revised reference at 76/2 against the reinforcement schedule. |
| 2 | §20.72 | The correction calls for planning one month ahead using the arrival month's production table. Compare [p. 32](../source/CampaignNorthAfrica.pdf#page=32) and keep the separate §20.63 scheduling note on p. 45 distinct. |
| 3 | §§41.5, 45.0 | Check the bombardment columns and Figure B in the air combat example. Some omissions can originate in print. |
| 3 | §§48, 52.6 | No explicit correction found for either the missing Player B repeat or the pasta disputes. The water correction is to §52.13. Silence leaves those questions open. |

## Text and coordinates

- The [Internet Archive item](https://archive.org/details/campaign-for-north-africa) lists the same original PDF by size and SHA-1 as the repository. Its [DjVu XML](https://archive.org/download/campaign-for-north-africa/The%20Campaign%20for%20North%20Africa_djvu.xml) has 192 page objects with word coordinates and confidence. The [searchable PDF](https://archive.org/download/campaign-for-north-africa/The%20Campaign%20for%20North%20Africa_text.pdf) has extractable text on all 192 pages. Both downloaded files matched the archive's SHA-1 records. Use the XML to propose crops and check page scaling before matching words. These are alternate recognition results from the same images.
- The PDFv10 [Land](https://www.spigames.net/PDFv10/CNA_LandGameRules.pdf) and [Air](https://www.spigames.net/PDFv10/CNA_AirGameRules.pdf) booklets contain no embedded text. PyMuPDF grayscale page renders at 36 dpi matched local pp. 1–47 and 48–95 respectively, including the guides.
- [Toni Cebrián's AsciiDoc files](https://github.com/tonicebrian/TheCampaignForNorthAfrica/tree/75a037f27346a7cd920a765a2f3cae965b1e07a3/sections) cover 01–65. The author cites OCR of the SPI Games PDFv2. [Section 52](https://raw.githubusercontent.com/tonicebrian/TheCampaignForNorthAfrica/75a037f27346a7cd920a765a2f3cae965b1e07a3/sections/section-52.adoc) has case anchors and links but retains OCR punctuation errors. Use for matching subcases. No license file was evident.

## Structured comparisons

[Living Rules data at c876922](https://github.com/basmith7/cna/tree/c8769224721feb252cef530a2099cb44efbd6f28/data) is the strongest structured lead. The [repository](https://github.com/basmith7/cna) was archived November 12, 2026 after a November 9 commit. I found no announced successor. Its [companion project](https://github.com/basmith7/cna-engine) also shows archived status and consumes the same data. The project declares CC0 for data, CC BY-SA 4.0 for prose and rulings, MIT for code, limited to rights held.

| Files under data/ | Use and limits |
|---|---|
| `spi-cases.json`, `tables/`, `schema/`, `errata/` | Compare heading IDs and 78 JSON table files. Keep seven patch files separate from base values. The [35-item change index](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/data/errata/INDEX.md) lists applied changes only. |
| `oa/{cw,de,it}.json`, `scenarios/` | Compare three national organization and arrival files and nine scenario starts. Some fields implement community rulings. |
| `map/raw/`, `map/corrections/`, `map/hexes.json`, `map/hexsides.json`, `map/seams.json`, `map/places.json` | Separate VASSAL readings from later corrections. Check coordinate conventions and aliases before comparing. |

The [source manifest](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/tools/sources.json) uses zero-based archive image indexes and the same AsciiDoc revision, errata PDF and VASSAL release identified here. Agreement across these sources can be inherited. [Open issue 200](https://github.com/basmith7/cna/issues/200) asks about river classes, hills, railways, the higher side at C0323/C0423, 424 unsettled map rows, §20.67 and formation charts. The [data guide](https://github.com/basmith7/cna/blob/c8769224721feb252cef530a2099cb44efbd6f28/data/README.md) flags fleet, coastal shipping and flak values awaiting print checks. The [changes page](https://basmith.net/cna/rules/changes) distinguishes amendments, unofficial decisions and variants.

## Corrected editions and completed forms

The [current VASSAL library](https://vassalengine.org/library/projects/The_Campaign_for_North_Africa_The_Desert_War_1940-43) lists [2.1.0](https://obj.vassalengine.org/gls/9/4/CNAv2.1.0.vmod), published August 24, 2025. Its metadata says 1978. The title, publisher, BGG 4815 and bundled rules identify the game. Static ZIP inspection confirmed the release digest and three integrated editions with July 2021 covers. The Air booklet's cover differs from the November description in the Living Rules manifest, despite matching hashes. Extractable text covers 48/48 Land, 28/28 Air and Logistics, and 12/18 Scenario pages. Land p. 34 incorporates §20.72. Air and Logistics p. 20 still jumps from Patrol to stage VI, and p. 23 retains the disputed pasta wording. The module changelog already incorporates D2228/D2328. No reuse grant was established for the bundled materials.

[Friend or Foe](https://friendorfoe.com/war/cfna/) credits Clay Stone for corrected PDFs. The linked directory was inaccessible during this check, so equivalence to VASSAL is unverified. The [five public workbooks](source-followup.md#five-public-workbooks) include equipment reference tabs as well as form and setup entries. The exports disagree in places. Formulas remain unvalidated. Norman Harman also updated VASSAL 2.1. His house rules are unofficial. The site's CC BY-SA notice has exceptions and does not establish the rights to each linked file.
