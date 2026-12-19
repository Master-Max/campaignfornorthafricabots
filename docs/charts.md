# Chart and counter guide index

The page links open the original PDF. The text links open searchable OCR. **Use the scan to read values.** A search hit locates the relevant chart, while the printed headings, columns, signs, symbols and footnotes determine how to use it.

The [machine-readable index](../data/charts/index.json) covers 89 pages. Its titles are short descriptions. Its case identifiers follow printed labels and the common chart index on [page 111](../source/CampaignNorthAfrica.pdf#page=111). Treat identifiers as case-sensitive strings and keep repeated entries. For example, 4.44b appears on Italian aircraft, the continuation of German aircraft and the Italian organization sheets. Rule [4.45](../data/rules/land.md#rule-4-45) explains the organization sheets. Rule numbers in the body and chart headings can disagree.

## Accuracy and regeneration

- Pages 91–95 depict the nine counter sections. Their small symbols rarely produce intelligible OCR. Use the [indexed color faces and manual labels](../visualization/counters.md) for piece identification. The original monochrome guide is included as independent evidence.
- Pages 96–179 have a separate OCR pass. It rotates page 99 counterclockwise and pages 102, 104, 107, 108 and 136 clockwise. It filters halftone dots, separates selected panels, then uses Tesseract word coordinates to preserve approximate spacing. A form feed separates panels. In particular, the three tables on page 102 are independent blocks.
- Some notes and schedules still interleave columns. Small punctuation, ditto marks and minus signs are especially vulnerable to filtering. Unit symbols in organization charts cannot be recovered reliably as text. The [initial OCR](../data/ocr/) remains available for comparison. No cells are certified for automatic rule execution.
- Edit [catalog.txt](../data/charts/catalog.txt) and run `.venv/bin/python -m campaign.charts` to refresh this index. Add `--ocr` to repeat the image pass with Tesseract 5 and English training data. Run `.venv/bin/python -m unittest tests.test_charts` to check the index, rotations and representative table separation.

<!-- catalog -->

## Counter Guides

| PDF | Contents | Search text |
|---|---|---|
| [91](../source/CampaignNorthAfrica.pdf#page=91) | Counter sections 1 and 2 | [TXT](../data/ocr/091.txt) |
| [92](../source/CampaignNorthAfrica.pdf#page=92) | Counter sections 3 and 4 | [TXT](../data/ocr/092.txt) |
| [93](../source/CampaignNorthAfrica.pdf#page=93) | Counter sections 5 and 6 | [TXT](../data/ocr/093.txt) |
| [94](../source/CampaignNorthAfrica.pdf#page=94) | Counter sections 7 and 8 | [TXT](../data/ocr/094.txt) |
| [95](../source/CampaignNorthAfrica.pdf#page=95) | Counter section 9, front and back | [TXT](../data/ocr/095.txt) |

## Common Charts

| PDF | Contents | Search text |
|---|---|---|
| [96](../source/CampaignNorthAfrica.pdf#page=96) | 6.3 · Capability point expenditure summary<br>15.53 · Organization size close assault modifications<br>16.6 · Patrol survival | [TXT](../data/charts/text/096.txt) |
| [97](../source/CampaignNorthAfrica.pdf#page=97) | 7.2 · Initiative ratings<br>9.4 · Stacking point values<br>11.4 · Land combat calculations<br>12.6 · Barrage against land units | [TXT](../data/charts/text/097.txt) |
| [98](../source/CampaignNorthAfrica.pdf#page=98) | 14.6 · Anti-armor fire combat results<br>15.89 · Prisoners captured<br>27.93 · Special Air Service Brigade raid<br>16.7 · Patrol reconnaissance<br>16.8 · Objective loss | [TXT](../data/charts/text/098.txt) |
| [99](../source/CampaignNorthAfrica.pdf#page=99) | 15.79 · Close assault combat results | [TXT](../data/charts/text/099.txt) |
| [100](../source/CampaignNorthAfrica.pdf#page=100) | 17.4 · Morale modifier<br>17.6 · Training<br>52.8 · Poisoning and sweetening wells<br>40.8 · Strafing | [TXT](../data/charts/text/100.txt) |
| [101](../source/CampaignNorthAfrica.pdf#page=101) | 19.5 · Maximum attachment<br>39.5 · Aircraft mission summary<br>29.61 · Weather | [TXT](../data/charts/text/101.txt) |
| [102](../source/CampaignNorthAfrica.pdf#page=102) | 20.3 · Replacement point conversion<br>21.38 · Breakdown<br>22.15 · Vehicle repair supply costs | [TXT](../data/charts/text/102.txt) |
| [103](../source/CampaignNorthAfrica.pdf#page=103) | 22.44 · Destroyed tanks repair<br>22.8 · Broken down vehicle repair<br>29.7 · Foul weather location<br>27.91 · Desert raider raids | [TXT](../data/charts/text/103.txt) |
| [104](../source/CampaignNorthAfrica.pdf#page=104) | 24.17 · Construction | [TXT](../data/charts/text/104.txt) |
| [105](../source/CampaignNorthAfrica.pdf#page=105) | 24.18 · Demolition<br>35.23 · Squadron capacity<br>38.37 · Aircraft refit<br>45.6 · Pilot and plane recovery | [TXT](../data/charts/text/105.txt) |
| [106](../source/CampaignNorthAfrica.pdf#page=106) | 40.4 · Scramble<br>42.27 · Air reconnaissance of land units<br>41.39 · Mining harbor by plane<br>45.4 · Air-air combat maneuver adjustment<br>45.5 · Tacair kill<br>49.19 · Fuel consumption<br>46.4 · Flak adjustment | [TXT](../data/charts/text/106.txt) |
| [107](../source/CampaignNorthAfrica.pdf#page=107) | 41.5 · Air bombardment and secondary barrage targets<br>Related pages [108](../source/CampaignNorthAfrica.pdf#page=108) | [TXT](../data/charts/text/107.txt) |
| [108](../source/CampaignNorthAfrica.pdf#page=108) | 41.5 · Air bombardment key<br>46.3 · Anti-aircraft combat results<br>50.2 · Ammunition consumption rates<br>58.5 · Abstract truck loss<br>Related pages [107](../source/CampaignNorthAfrica.pdf#page=107) | [TXT](../data/charts/text/108.txt) |
| [109](../source/CampaignNorthAfrica.pdf#page=109) | 52.7 · Water availability<br>54.12 · Supply dump capacity<br>54.17 · Supply dump demolition<br>54.2 · Truck characteristics | [TXT](../data/charts/text/109.txt) |
| [110](../source/CampaignNorthAfrica.pdf#page=110) | 54.5 · Equivalent weights<br>55.3 · Port capacity and efficiency level | [TXT](../data/charts/text/110.txt) |
| [111](../source/CampaignNorthAfrica.pdf#page=111) | Index to common charts and tables | [TXT](../data/charts/text/111.txt) |

## Commonwealth Charts

| PDF | Contents | Search text |
|---|---|---|
| [112](../source/CampaignNorthAfrica.pdf#page=112) | 4.44A · Commonwealth aircraft characteristics, fighters and fighter-bombers<br>Related pages [113](../source/CampaignNorthAfrica.pdf#page=113) | [TXT](../data/charts/text/112.txt) |
| [113](../source/CampaignNorthAfrica.pdf#page=113) | 4.44A · Commonwealth aircraft, bombers, flying boats, transports and reconnaissance<br>Related pages [112](../source/CampaignNorthAfrica.pdf#page=112) | [TXT](../data/charts/text/113.txt) |
| [114](../source/CampaignNorthAfrica.pdf#page=114) | 4.43a · Commonwealth land unit reinforcement schedule<br>Related pages [115](../source/CampaignNorthAfrica.pdf#page=115) | [TXT](../data/charts/text/114.txt) |
| [115](../source/CampaignNorthAfrica.pdf#page=115) | 4.43a · Commonwealth land unit reinforcements, continued and notes<br>Related pages [114](../source/CampaignNorthAfrica.pdf#page=114) | [TXT](../data/charts/text/115.txt) |
| [116](../source/CampaignNorthAfrica.pdf#page=116) | 4.44B · Commonwealth organization at arrival, key and 1st Armored Division<br>Related pages [117](../source/CampaignNorthAfrica.pdf#page=117) | [TXT](../data/charts/text/116.txt) |
| [117](../source/CampaignNorthAfrica.pdf#page=117) | 4.44B · British 2nd and 7th Armored Divisions<br>Related pages [116](../source/CampaignNorthAfrica.pdf#page=116) [118](../source/CampaignNorthAfrica.pdf#page=118) | [TXT](../data/charts/text/117.txt) |
| [118](../source/CampaignNorthAfrica.pdf#page=118) | 4.44B · British 8th Armored and 44th (Home Counties) Infantry Divisions<br>Related pages [117](../source/CampaignNorthAfrica.pdf#page=117) [119](../source/CampaignNorthAfrica.pdf#page=119) | [TXT](../data/charts/text/118.txt) |
| [119](../source/CampaignNorthAfrica.pdf#page=119) | 4.44B · 10th Armored, 50th (Northumbrian) Infantry and 1st Army Tank Brigade<br>Related pages [118](../source/CampaignNorthAfrica.pdf#page=118) [120](../source/CampaignNorthAfrica.pdf#page=120) | [TXT](../data/charts/text/119.txt) |
| [120](../source/CampaignNorthAfrica.pdf#page=120) | 4.44B · 51st (Highland) and 70th Infantry Divisions<br>Related pages [119](../source/CampaignNorthAfrica.pdf#page=119) [121](../source/CampaignNorthAfrica.pdf#page=121) | [TXT](../data/charts/text/120.txt) |
| [121](../source/CampaignNorthAfrica.pdf#page=121) | 4.44B · 22nd Armored Brigade, Selby Force, Matruh, 22nd Guards Brigade and anti-tank regiments<br>Related pages [120](../source/CampaignNorthAfrica.pdf#page=120) [122](../source/CampaignNorthAfrica.pdf#page=122) | [TXT](../data/charts/text/121.txt) |
| [122](../source/CampaignNorthAfrica.pdf#page=122) | 4.44B · Unassigned armor and British infantry units<br>Related pages [121](../source/CampaignNorthAfrica.pdf#page=121) [123](../source/CampaignNorthAfrica.pdf#page=123) | [TXT](../data/charts/text/122.txt) |
| [123](../source/CampaignNorthAfrica.pdf#page=123) | 4.44B · Unassigned artillery units<br>Related pages [122](../source/CampaignNorthAfrica.pdf#page=122) [124](../source/CampaignNorthAfrica.pdf#page=124) | [TXT](../data/charts/text/123.txt) |
| [124](../source/CampaignNorthAfrica.pdf#page=124) | 4.44B · Unassigned anti-aircraft units and 6th Australian Division<br>Related pages [123](../source/CampaignNorthAfrica.pdf#page=123) [125](../source/CampaignNorthAfrica.pdf#page=125) | [TXT](../data/charts/text/124.txt) |
| [125](../source/CampaignNorthAfrica.pdf#page=125) | 4.44B · 9th Australian Division and 18th Australian Brigade<br>Related pages [124](../source/CampaignNorthAfrica.pdf#page=124) [126](../source/CampaignNorthAfrica.pdf#page=126) | [TXT](../data/charts/text/125.txt) |
| [126](../source/CampaignNorthAfrica.pdf#page=126) | 4.44B · 4th Indian Division and 3rd Indian Motorized Brigade<br>Related pages [125](../source/CampaignNorthAfrica.pdf#page=125) [127](../source/CampaignNorthAfrica.pdf#page=127) | [TXT](../data/charts/text/126.txt) |
| [127](../source/CampaignNorthAfrica.pdf#page=127) | 4.44B · 5th Indian Division and unassigned Indian units<br>Related pages [126](../source/CampaignNorthAfrica.pdf#page=126) [128](../source/CampaignNorthAfrica.pdf#page=128) | [TXT](../data/charts/text/127.txt) |
| [128](../source/CampaignNorthAfrica.pdf#page=128) | 4.44B · 10th Indian Division, 18th Indian and 161st Indian Motor Brigades<br>Related pages [127](../source/CampaignNorthAfrica.pdf#page=127) [129](../source/CampaignNorthAfrica.pdf#page=129) | [TXT](../data/charts/text/128.txt) |
| [129](../source/CampaignNorthAfrica.pdf#page=129) | 4.44B · 2nd New Zealand Division and unassigned South African units<br>Related pages [128](../source/CampaignNorthAfrica.pdf#page=128) [130](../source/CampaignNorthAfrica.pdf#page=130) | [TXT](../data/charts/text/129.txt) |
| [130](../source/CampaignNorthAfrica.pdf#page=130) | 4.44B · 1st South African Infantry Division and unassigned New Zealand units<br>Related pages [129](../source/CampaignNorthAfrica.pdf#page=129) [131](../source/CampaignNorthAfrica.pdf#page=131) | [TXT](../data/charts/text/130.txt) |
| [131](../source/CampaignNorthAfrica.pdf#page=131) | 4.44B · 2nd South African Infantry Division and 1st Free French Brigade<br>Related pages [130](../source/CampaignNorthAfrica.pdf#page=130) [132](../source/CampaignNorthAfrica.pdf#page=132) | [TXT](../data/charts/text/131.txt) |
| [132](../source/CampaignNorthAfrica.pdf#page=132) | 4.44B · 2nd Free French, Greek and Polish brigades and unassigned Allied units<br>Related pages [131](../source/CampaignNorthAfrica.pdf#page=131) | [TXT](../data/charts/text/132.txt) |
| [133](../source/CampaignNorthAfrica.pdf#page=133) | 4.46a · Commonwealth unit characteristics<br>Related pages [134](../source/CampaignNorthAfrica.pdf#page=134) | [TXT](../data/charts/text/133.txt) |
| [134](../source/CampaignNorthAfrica.pdf#page=134) | 4.46a · Commonwealth unit characteristics, continued and key<br>Related pages [133](../source/CampaignNorthAfrica.pdf#page=133) | [TXT](../data/charts/text/134.txt) |
| [135](../source/CampaignNorthAfrica.pdf#page=135) | 19.31 · Commonwealth formation organization | [TXT](../data/charts/text/135.txt) |
| [136](../source/CampaignNorthAfrica.pdf#page=136) | 4.46b · Italian unit characteristics | [TXT](../data/charts/text/136.txt) |
| [137](../source/CampaignNorthAfrica.pdf#page=137) | 4.46c · German unit characteristics | [TXT](../data/charts/text/137.txt) |
| [138](../source/CampaignNorthAfrica.pdf#page=138) | 4.47 · Commonwealth tank and gun characteristics | [TXT](../data/charts/text/138.txt) |
| [139](../source/CampaignNorthAfrica.pdf#page=139) | 4.48 · Italian tank and gun characteristics | [TXT](../data/charts/text/139.txt) |
| [140](../source/CampaignNorthAfrica.pdf#page=140) | 4.49 · German tank and gun characteristics | [TXT](../data/charts/text/140.txt) |
| [141](../source/CampaignNorthAfrica.pdf#page=141) | 20.78 · Commonwealth production system<br>20.78A · Truck production<br>20.78B · Infantry production<br>20.78C · Production chart<br>27.54 · Raid on Rommel | [TXT](../data/charts/text/141.txt) |
| [142](../source/CampaignNorthAfrica.pdf#page=142) | 30.6 · Commonwealth fleet reinforcement schedule<br>32.47 · Commonwealth simplified supply availability<br>34.86 · Commonwealth pilot arrival<br>42.53 · Air reconnaissance of Axis naval convoys | [TXT](../data/charts/text/142.txt) |
| [143](../source/CampaignNorthAfrica.pdf#page=143) | 34.84 · Commonwealth airplane reinforcement and squadron withdrawal | [TXT](../data/charts/text/143.txt) |

## Axis Charts

| PDF | Contents | Search text |
|---|---|---|
| [144](../source/CampaignNorthAfrica.pdf#page=144) | 4.44b · Italian aircraft characteristics<br>4.44c · German aircraft characteristics<br>Related pages [145](../source/CampaignNorthAfrica.pdf#page=145) | [TXT](../data/charts/text/144.txt) |
| [145](../source/CampaignNorthAfrica.pdf#page=145) | 4.44b · German aircraft characteristics, continued<br>4.43b · Axis land unit reinforcement schedule<br>Related pages [144](../source/CampaignNorthAfrica.pdf#page=144) [146](../source/CampaignNorthAfrica.pdf#page=146) | [TXT](../data/charts/text/145.txt) |
| [146](../source/CampaignNorthAfrica.pdf#page=146) | 4.43b · Axis land unit reinforcements, continued and notes<br>Related pages [145](../source/CampaignNorthAfrica.pdf#page=145) | [TXT](../data/charts/text/146.txt) |
| [147](../source/CampaignNorthAfrica.pdf#page=147) | 4.44b · Italian organization at arrival, key and Ariete<br>Related pages [148](../source/CampaignNorthAfrica.pdf#page=148) | [TXT](../data/charts/text/147.txt) |
| [148](../source/CampaignNorthAfrica.pdf#page=148) | 4.44b · Littorio, 1st and 2nd Libyan Divisions<br>Related pages [147](../source/CampaignNorthAfrica.pdf#page=147) [149](../source/CampaignNorthAfrica.pdf#page=149) | [TXT](../data/charts/text/148.txt) |
| [149](../source/CampaignNorthAfrica.pdf#page=149) | 4.44b · Libyan Tank Command, Pistoia and Sabratha<br>Related pages [148](../source/CampaignNorthAfrica.pdf#page=148) [150](../source/CampaignNorthAfrica.pdf#page=150) | [TXT](../data/charts/text/149.txt) |
| [150](../source/CampaignNorthAfrica.pdf#page=150) | 4.44b · Gruppo Maletti and Pavia<br>Related pages [149](../source/CampaignNorthAfrica.pdf#page=149) [151](../source/CampaignNorthAfrica.pdf#page=151) | [TXT](../data/charts/text/150.txt) |
| [151](../source/CampaignNorthAfrica.pdf#page=151) | 4.44b · Bologna and Trieste<br>Related pages [150](../source/CampaignNorthAfrica.pdf#page=150) [152](../source/CampaignNorthAfrica.pdf#page=152) | [TXT](../data/charts/text/151.txt) |
| [152](../source/CampaignNorthAfrica.pdf#page=152) | 4.44b · Savona and Brescia<br>Related pages [151](../source/CampaignNorthAfrica.pdf#page=151) [153](../source/CampaignNorthAfrica.pdf#page=153) | [TXT](../data/charts/text/152.txt) |
| [153](../source/CampaignNorthAfrica.pdf#page=153) | 4.44b · Catanzaro and Trento<br>Related pages [152](../source/CampaignNorthAfrica.pdf#page=152) [154](../source/CampaignNorthAfrica.pdf#page=154) | [TXT](../data/charts/text/153.txt) |
| [154](../source/CampaignNorthAfrica.pdf#page=154) | 4.44b · Giovani Fascisti, Folgore, reconnaissance and Saharan detachment<br>Related pages [153](../source/CampaignNorthAfrica.pdf#page=153) [155](../source/CampaignNorthAfrica.pdf#page=155) | [TXT](../data/charts/text/154.txt) |
| [155](../source/CampaignNorthAfrica.pdf#page=155) | 4.44b · Benghazi and Tobruk garrisons<br>Related pages [154](../source/CampaignNorthAfrica.pdf#page=154) [156](../source/CampaignNorthAfrica.pdf#page=156) | [TXT](../data/charts/text/155.txt) |
| [156](../source/CampaignNorthAfrica.pdf#page=156) | 4.44b · Bardia and Derna garrisons<br>Related pages [155](../source/CampaignNorthAfrica.pdf#page=155) [157](../source/CampaignNorthAfrica.pdf#page=157) | [TXT](../data/charts/text/156.txt) |
| [157](../source/CampaignNorthAfrica.pdf#page=157) | 4.44b · Giarabub oasis, minor garrisons and unassigned armored units<br>Related pages [156](../source/CampaignNorthAfrica.pdf#page=156) [158](../source/CampaignNorthAfrica.pdf#page=158) | [TXT](../data/charts/text/157.txt) |
| [158](../source/CampaignNorthAfrica.pdf#page=158) | 4.44b · Assigned units without a parent formation, battle groups, infantry and reconnaissance<br>Related pages [157](../source/CampaignNorthAfrica.pdf#page=157) [159](../source/CampaignNorthAfrica.pdf#page=159) | [TXT](../data/charts/text/158.txt) |
| [159](../source/CampaignNorthAfrica.pdf#page=159) | 4.44b · Unassigned gun units and 3rd CCNN Division<br>Related pages [158](../source/CampaignNorthAfrica.pdf#page=158) [160](../source/CampaignNorthAfrica.pdf#page=160) | [TXT](../data/charts/text/159.txt) |
| [160](../source/CampaignNorthAfrica.pdf#page=160) | 4.44b · Italian Blackshirt units, 1st and 2nd CCNN Divisions<br>Related pages [159](../source/CampaignNorthAfrica.pdf#page=159) [161](../source/CampaignNorthAfrica.pdf#page=161) | [TXT](../data/charts/text/160.txt) |
| [161](../source/CampaignNorthAfrica.pdf#page=161) | 4.44b · 4th CCNN Division and unassigned Blackshirt units<br>Related pages [160](../source/CampaignNorthAfrica.pdf#page=160) | [TXT](../data/charts/text/161.txt) |
| [162](../source/CampaignNorthAfrica.pdf#page=162) | 4.45c · German organization at arrival, 5th Light (later 21st Panzer) and Sonderverband 288<br>Related pages [163](../source/CampaignNorthAfrica.pdf#page=163) | [TXT](../data/charts/text/162.txt) |
| [163](../source/CampaignNorthAfrica.pdf#page=163) | 4.45c · 15th Panzer Division and 300th Oasis Battalion<br>Related pages [162](../source/CampaignNorthAfrica.pdf#page=162) [164](../source/CampaignNorthAfrica.pdf#page=164) | [TXT](../data/charts/text/163.txt) |
| [164](../source/CampaignNorthAfrica.pdf#page=164) | 4.45c · 164th Light Afrika, Fallschirmjäger-Brigade Ramcke and unassigned infantry<br>Related pages [163](../source/CampaignNorthAfrica.pdf#page=163) [165](../source/CampaignNorthAfrica.pdf#page=165) | [TXT](../data/charts/text/164.txt) |
| [165](../source/CampaignNorthAfrica.pdf#page=165) | 4.45c · Kampfgruppen headquarters and non-divisional artillery<br>Related pages [164](../source/CampaignNorthAfrica.pdf#page=164) [166](../source/CampaignNorthAfrica.pdf#page=166) | [TXT](../data/charts/text/165.txt) |
| [166](../source/CampaignNorthAfrica.pdf#page=166) | 4.45c · Unassigned anti-air units and 90th Light Division<br>Related pages [165](../source/CampaignNorthAfrica.pdf#page=165) | [TXT](../data/charts/text/166.txt) |
| [167](../source/CampaignNorthAfrica.pdf#page=167) | 4.46a · Commonwealth unit characteristics<br>Related pages [168](../source/CampaignNorthAfrica.pdf#page=168) | [TXT](../data/charts/text/167.txt) |
| [168](../source/CampaignNorthAfrica.pdf#page=168) | 4.46a · Commonwealth unit characteristics, continued and key<br>Related pages [167](../source/CampaignNorthAfrica.pdf#page=167) | [TXT](../data/charts/text/168.txt) |
| [169](../source/CampaignNorthAfrica.pdf#page=169) | 4.46b · Italian unit characteristics<br>Related pages [170](../source/CampaignNorthAfrica.pdf#page=170) | [TXT](../data/charts/text/169.txt) |
| [170](../source/CampaignNorthAfrica.pdf#page=170) | 4.46b · Italian unit characteristics, continued and key<br>Related pages [169](../source/CampaignNorthAfrica.pdf#page=169) | [TXT](../data/charts/text/170.txt) |
| [171](../source/CampaignNorthAfrica.pdf#page=171) | 4.46c · German unit characteristics | [TXT](../data/charts/text/171.txt) |
| [172](../source/CampaignNorthAfrica.pdf#page=172) | 4.48 · Italian tank and gun characteristics | [TXT](../data/charts/text/172.txt) |
| [173](../source/CampaignNorthAfrica.pdf#page=173) | 4.49 · German tank and gun characteristics | [TXT](../data/charts/text/173.txt) |
| [174](../source/CampaignNorthAfrica.pdf#page=174) | 19.32 · Italian formation organization | [TXT](../data/charts/text/174.txt) |
| [175](../source/CampaignNorthAfrica.pdf#page=175) | 19.33 · German formation organization | [TXT](../data/charts/text/175.txt) |
| [176](../source/CampaignNorthAfrica.pdf#page=176) | 20.66 · Axis replacement pool and German and Italian production<br>20.66a · Axis truck production | [TXT](../data/charts/text/176.txt) |
| [177](../source/CampaignNorthAfrica.pdf#page=177) | 30.46 · Chariot raid<br>32.46 · Axis simplified supply availability<br>32.66 · Simple Axis naval convoy bombing<br>34.85 · Axis airplane reinforcement | [TXT](../data/charts/text/177.txt) |
| [178](../source/CampaignNorthAfrica.pdf#page=178) | 44.5 · Maltese air facility construction<br>34.89a · Italian pilot arrival<br>34.89b · German pilot arrival<br>44.41 · Axis strategic airforce commitment<br>44.42 · Axis Malta availability | [TXT](../data/charts/text/178.txt) |
| [179](../source/CampaignNorthAfrica.pdf#page=179) | 56.4 · Axis naval convoy level<br>56.5 · Axis naval convoy capacity<br>4.47 · Commonwealth tank and gun characteristics | [TXT](../data/charts/text/179.txt) |
