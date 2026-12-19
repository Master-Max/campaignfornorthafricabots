# Additional sources for SPI’s The Campaign for North Africa

Checked 2026-12-19. Start with the [September print scan](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf) for corrections and the [workbooks](#five-public-workbooks) for comparison data. The [registry](../data/external/sources.json) pins the scan and identifies the live spreadsheets. This search adds no rulings or review approvals. The external files remain outside the repository. Public access does not establish permission to redistribute them.

The [supplied Land cover](../source/CampaignNorthAfrica.pdf#page=1) carries a 1979 copyright. The [VASSAL listing](https://vassalengine.org/library/projects/The_Campaign_for_North_Africa_The_Desert_War_1940-43) uses 1978. A [prepublication advertisement](https://www.spigames.net/PDFv9/WIP_CNA_Done.pdf#page=12) promises December 1978 availability. Pratuch dates release to June 1979 in [*Moves* 49, printed p. 16, right column](https://www.wargameacademy.org/ARTICLES/CNA-Moves-n49-p15-fm1980.pdf#page=3). These dates alone do not establish separate printings. Identify the game by SPI, Richard Berg, the subtitle *The Desert War 1940–43* on the supplied cover and the component being compared.

## September 1979 printed addenda

[Web Grognards’ game index](https://grognard.com/m-article-page-list.aspx?GameID=c045) credits Decision Games for [this four-page scan](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf), registered as `spi-sep1979-scan`. The first page dates the addenda to September 1979. The PDF metadata identifies Epson Scan 2 and June 25, 2021. All four pages opened as 300 dpi images without searchable text. The physical copy and its chain of custody remain unidentified. Keep the [at-press addenda](../source/CampaignNorthAfrica.pdf#page=45) and [2015 retyping](https://www.spigames.net/db_pages/ERR_CampaignforNorthAfrica.pdf) separate.

To check the file without updating the archive, run from the repository root. The command below succeeded with curl. Other pages on this host returned HTTP 403 to some clients.

```sh
work=$(mktemp -d)
curl --fail --location --silent --show-error \
  'https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf' -o "$work/addenda.pdf"
.venv/bin/python - "$work/addenda.pdf" <<'PY'
import hashlib, json, pathlib, sys
import pymupdf
registry = json.loads(pathlib.Path("data/external/sources.json").read_text())
record = next(s for s in registry["sources"] if s["id"] == "spi-sep1979-scan")
pdf = pathlib.Path(sys.argv[1])
assert hashlib.sha256(pdf.read_bytes()).hexdigest() == record["sha256"]
with pymupdf.open(pdf) as doc:
    assert len(doc) == record["pages"]
    for page in doc:
        image, = page.get_images()
        print(page.number + 1, image[2:4], len(page.get_text()))
PY
```

### Locate the 119 indexed items

Use the suffix of each [retyping index ID](../data/external/september-1979.json), e.g. `021` for `sep1979-021`. Ranges give the **start** of each item in the scan, counting columns from the left. The index’s own page and column fields still refer to the retyping. These locators are for navigation, with no claim that all summaries match print.

| Scan page | Left | Middle | Right |
|---|---|---|---|
| [1](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=1) | `001–013` | `014–030` | `031–047` |
| [2](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=2) | `048–067` | `068–088` | `089–106` |
| [4](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=4) | `107–109` | `110–113` | `114–119` |

Items `013`, `067`, `109` and `113` continue at the top of the next column. The three formation tables fall outside the prose ranges. They accompany `009`, §4.44b item 1.

| Scan location | Organization at arrival | Local comparison |
|---|---|---|
| [3, upper](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=3) | 61st Sirte | Compare the arrival column with [Italian reinforcements](../source/CampaignNorthAfrica.pdf#page=145). Keep `3/10` as a string. |
| [3, lower](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=3) | 62nd Marmarica | Note a, LXII(L) Tank Bn. Check [Libyan Tank Command](../source/CampaignNorthAfrica.pdf#page=149) and [§60.31](../source/CampaignNorthAfrica.pdf#page=78) at `C3918`. |
| [4, below the columns](https://grognard.com/scans/CNA%20Addenda%20Sep%2079.pdf#page=4) | 63rd Cirene | Note a, LXIII(L) Tank Bn. Check the same sources at `C4120`. Distinguish permanent organization from initial attachment. |

Two readings differ from the retyping. In `090` (§43.12), scan p. 2 right reads `Ju88D` where the retyping has `Ju8SD`. In `118` (§§62.41 and 63.41), scan p. 4 right reads `Benghazi` where the retyping has `Beghazi`. In contrast, both competing definitions of spring in `063` and `064` occur in print on p. 2 left. The scan alone cannot settle that disagreement.

### Which copies share evidence

The [Web Grognards text](https://grognard.com/errata1/cna.html) credits John Kula, the Strategy Gaming Society and Andrew Webber. [Wargame Academy](https://www.wargameacademy.org/CNA/CNA_errata.html) explicitly credits Web Grognards. Both pages opened and contain the same two unusual spellings as the retyping. More directly, [cna1.gif](https://grognard.com/errata1/cna1.gif) and [cna2.gif](https://grognard.com/errata1/cna2.gif) match the two images on p. 4 of the retyping pixel for pixel. To reproduce, use PyMuPDF’s `get_images()` and `extract_image()` on that page and compare Pillow `convert("RGB").tobytes()` for each image and its corresponding GIF. Sizes were 668 × 441 and 665 × 797. This establishes shared table images. The direction of copying is unknown.

## Five public workbooks

[Friend or Foe](https://friendorfoe.com/war/cfna/) links these Google Sheets. All five XLSX exports opened without sign-in. The counts below include templates and reference tabs. The workbooks are live, and even repeated exports of the master yielded different ZIP hashes. Record retrieval date, tab, cell, value type, formula and cached value for any subsequent comparison. No formulas were executed or certified.

| XLSX export | Tabs | Example locators |
|---|---:|---|
| [Master v6.2](https://docs.google.com/spreadsheets/d/1urmt8acXCOZq9WuXBI8-4RxK3NPG2Tg_A5wWUFHzIzE/export?format=xlsx) | 11 | `Summary`, `Rear Area`, `Axis Convoy`, `Logistics`, `Air Power`, three templates and the reference tabs below |
| [Campaign Allies](https://docs.google.com/spreadsheets/d/1c7FoyY8qjqFw_oa3iaT94BZl2XFhjegHxGLh7t1Xj2s/export?format=xlsx) | 24 | `Matruh!B2`, `7ArmDiv`, `4IndDiv` |
| [Campaign Axis](https://docs.google.com/spreadsheets/d/12u5HLB_FNOj2mykVmyTIqWnUmQN4hwBWktG3_PwXFYI/export?format=xlsx) | 38 | `62Mar!B19` and `63Cir!B19` identify HQs. Both tabs list attached tanks at `B41`. Compare with `LTC` and the two notes above. |
| [Crusader Allies](https://docs.google.com/spreadsheets/d/1eJ1qO-AgJ4b3PvOgVxNA2v803Ou_j-Ex85w1YaGLEhY/export?format=xlsx) | 39 | `Tobruk!B2`, `70InfDiv`, `PolBde` |
| [Crusader Axis](https://docs.google.com/spreadsheets/d/1MGQy_O_WikzOm1c7BSsgKQ2xq5Ue3Nm_NF8RgyTOrM4/export?format=xlsx) | 18 | `Ariete!B2`, `Pavia`, `Naval Convoy` |

All five include the following tabs. Read `B1` for each tab’s version. For offline inspection open the export with Python’s `zipfile`, resolve sheet names from `xl/workbook.xml` through `xl/_rels/workbook.xml.rels`, then find the cell by its `r` attribute in the corresponding worksheet XML. For type `s`, use the zero-based index in `v` to find the string in `xl/sharedStrings.xml`. Keep `f` (formula) separate from `v` (stored value). Avoid treating a blank, dash, zero and a parenthesized rating as interchangeable.

| Master tab | Section starts | Check against the supplied scan |
|---|---|---|
| `Aircrafts` v1.3, Sep 2024 | `C2`, `C77`, `C107` | [pp. 112–113](../source/CampaignNorthAfrica.pdf#page=112) and [144–145](../source/CampaignNorthAfrica.pdf#page=144). Compare Gladiator II fuel in `H9` with correction `008`. |
| `Tanks-Guns` v1.0, Dec 2021 | `C3`, `C41`, `C69` | [pp. 138–140](../source/CampaignNorthAfrica.pdf#page=138) and duplicates on pp. 172, 173 and 179. Compare Pz IIIE row 73 and Marder III row 99 with `018`. `N5` and `P5` contain formulas. |
| `Units` v1.0, Dec 2021 | `B3`, `B49`, `B101` | [pp. 133–134](../source/CampaignNorthAfrica.pdf#page=133), 136–137 and [167–171](../source/CampaignNorthAfrica.pdf#page=167). Check both the printed key and the unit ID. |

Matching version labels conceal material differences. In `Aircrafts!D116` the master stores 140 for Ju. 88C range and Crusader Allies stores 6. [Page 144, bottom row](../source/CampaignNorthAfrica.pdf#page=144) shows 140 beside a TacAir value of 6. In `Units!D68` the master stores numeric 10 where Campaign Axis has text `10+`. For ID `f`, `Units!K55:L55` reverses the signs between the master and Campaign Allies. Inspect the parenthesized ratings on [p. 169](../source/CampaignNorthAfrica.pdf#page=169) before interpreting either encoding. These are comparison prompts for S03 and S06.

## Period sources and other aids

| Retrieved material | Useful locations and limits |
|---|---|
| [Development reports from *Moves* and *Strategy & Tactics*](https://www.spigames.net/PDFv9/WIP_CNA_Done.pdf) | Searchable 13-page compilation with 2022 Russell Gifford metadata. See pp. 7–9 for organization and arrival research, competing accounts of the Sherwood Foresters and 10th Indian Division, and uncertainty about replacements and truck counts. These reports describe work in progress. |
| [Thomas G. Pratuch, *Moves* 49, Feb–Mar 1980](https://www.wargameacademy.org/ARTICLES/CNA-Moves-n49-p15-fm1980.pdf#page=2) | The [directory](https://www.wargameacademy.org/CNA/CNA_art.html) says p. 12. The scanned article actually occupies printed pp. 15–16, PDF pp. 2–3. Page 15 has counter faces and a component inventory including a 16-page historical booklet. Page 16 discusses the three printed schedules and counts 12 separate log sheets. Compare [sequence records](../game/sequence.md) and the paired forms below. This is a contemporary review. The [192-page manifest](../data/chunks.json) has no separate historical booklet. This search found no verified copy of that booklet. |
| [SPI Games single-panel logs](https://www.spigames.net/PDFv12/CNALogs1PersPage.pdf) | Inspected all 13 pages of the 2026 Gifford PDF. Page 4 is the cover, p. 5 combines supply summary and requisition, p. 12 contains repeated squadron panels. Use this layout to locate forms, then check [pp. 180–181](../source/CampaignNorthAfrica.pdf#page=180) and the [13 local form IDs](../data/logs/forms.json). Retain the printed personal photocopying restriction. |
| [Limey Yank comparison sheet](https://limeyyankgames.co.uk/sites/default/files/images/Shop/CNA_Err.jpg) and [catalog](https://limeyyankgames.co.uk/node/3481) | The 600 × 459 preview groups proposed corrections by sheet number. It explicitly mixes SPI counter addenda with additional changes and labels two unofficial. Compare the first row’s 63 Cir, 157 and 158 stripes with [p. 45, counter section 1](../source/CampaignNorthAfrica.pdf#page=45). Use the original faces for color and identity. |
