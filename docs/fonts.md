# Type on the paper forms

The [log comparison](../review-logs.html) shows the scanned vehicle repair sheet and a filled example. Its heading is a useful test of the narrow spacing and heavy serifs visible on [PDF page 181](../source/CampaignNorthAfrica.pdf#page=181). The original page image remains the reference for exact letterforms.

## Evidence

In [Graphics and Physical Systems Design, printed p. 62](https://brtrain.wordpress.com/wp-content/uploads/2020/11/graphics-and-physical-systems-design-ras.pdf#page=18), SPI designer Redmond A. Simonsen describes using Times Roman and Univers, including Univers 65 and condensed Univers 67 on counters. This is first-hand evidence about his working practice. It does not identify the typesetting of every label in this particular game.

The scan has high-contrast serif titles and column headings, small sans-serif copyright text and a heavy geometric wordmark. The following substitutes reproduce those broad distinctions. The original metal or phototype cuts, size settings and tracking have not been established. The counter scans keep the printed lettering.

| SVG role | Bundled family | Weights | Intended use |
|---|---|---|---|
| `serif` | [Tinos](../assets/fonts/tinos-LICENSE.txt) | 400, 700 | Body and Times-style form headings |
| `sans` | [Arimo](../assets/fonts/arimo-LICENSE.txt) | 400, 700 | Small sans-serif captions and labels |
| `display` | [Jost](../assets/fonts/jost-LICENSE.txt) | 900 | Heavy geometric wordmark |

## Offline packaging

[Fontsource packages](../assets/fonts/sources.json) supply the unmodified Latin WOFF2 files. The manifest records exact package versions, download locations, package integrity values and each font’s SHA-256. The three upstream SIL Open Font License 1.1 notices are retained in [assets/fonts](../assets/fonts/). Each exported style also carries the corresponding notices. No proprietary face is bundled.

```python
from xml.etree import ElementTree as ET
from campaign.fonts import font_css

svg = ET.Element('svg', xmlns='http://www.w3.org/2000/svg')
ET.SubElement(svg, 'style').text = font_css('serif', 'sans', 'display')
ET.SubElement(svg, 'text', x='8', y='24', **{
    'font-family': 'Tinos, serif', 'font-weight': '700'
}).text = 'Vehicle Location'
```

Embed the style once per standalone SVG. The XML serializer escapes the license text. A renderer that ignores embedded web fonts, or a character outside the Latin subset, may use a fallback face with different metrics. Inspect standalone SVGs in a browser with networking disabled when assessing line breaks and alignment.
