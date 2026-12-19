"""Compare provisional map records with small registered source crops."""
import argparse
import base64
from collections import Counter, defaultdict
from html import escape
from io import BytesIO
import json
import math
from pathlib import Path

from PIL import ImageDraw, ImageFont

from campaign import stitch_crop

ROOT = Path(__file__).resolve().parents[1]
FILLS = dict(clear='#faedc4', salt_marsh='#e8d481', desert='#edbc42',
             rock_gravel='#edce87', rough='#bba16c', mountain='#93743f',
             heavy_vegetation='#8ca557', delta='#c3c376', swamp='#a8bc87',
             sea='#87bfdd', coast='#b3d6ce')
ROUTES = ('road', 'unfinished_road', 'track', 'railroad', 'unfinished_railroad')
SIDES = dict(wadi='#52844c', major_river='#137bbe', minor_river='#3d9fcf',
             slope='#c38936', ridge='#844514', escarpment='#403224', border='#97453b')
POINTS = dict(port='⚓', village_bir='●', oasis='✳', major_city='▦', airfield='△',
              flying_boat_basin='B', flying_boat_alighting_area='A', training_area='III')
LEGEND = (*FILLS, *POINTS, *ROUTES, *SIDES, 'off_map_airbases')
QUARANTINE = {'luna-nile.jsonl': 'Misplaced river and settlement readings near Cairo and Alexandria. Recheck entire batch.'}
SAMPLES = [('Tobruk', 'C4807'), ('Cairo', 'E1829'), ('A–B join', 'B1901'),
           ('Malta', 'M0305'), ('Wadi', 'A0106')]
# Regular point-up hexes at the nominal printed pitch, in crop pixels.
PITCH = 188
R = PITCH / math.sqrt(3)


def rows(path):
    with (ROOT / path).open() as stream:
        for n, line in enumerate(stream, 1):
            yield f'{path}:{n}', json.loads(line)


def labeled(image, centers, key, side=None):
    """Mark centers on a copy. Two pointers stop short of the queried side."""
    out = image.copy()
    draw = ImageDraw.Draw(out, 'RGBA')
    font = ImageFont.load_default(size=17)
    x, y = centers[key]
    for k, (u, v) in centers.items():
        a, b = image.width//2 + u-x, image.height//2 + v-y
        if not (0 <= a < image.width and 0 <= b < image.height):
            continue
        color = '#992444' if k in (key, side) else '#163646'
        draw.rounded_rectangle((a-33,b-60,a+33,b-36), 5, fill=color)
        draw.text((a,b-48), k, font=font, anchor='mm', fill='white')
    if side:
        dx, dy = centers[side][0]-x, centers[side][1]-y
        for factor, sign in ((.39, 1), (.61, -1)):
            a, b = image.width/2+dx*factor, image.height/2+dy*factor
            tip = [(a-.07*dx*sign-.05*dy,b-.07*dy*sign+.05*dx),
                   (a,b),(a-.07*dx*sign+.05*dy,b-.07*dy*sign-.05*dx)]
            for color, width in [('white', 8), ('#992444', 4)]:
                draw.line(tip, fill=color, width=width)
    return out


class Index:
    def __init__(self):
        atlas = json.loads((ROOT/'data/map/atlas.json').read_text())['hexes']
        self.xy = {h['id']: (PITCH*(h['q']+h['r']/2), 1.5*R*h['r']) for h in atlas}
        self.cells = {h['id']: dict(h, ref=ref) for ref, h in rows('data/semantic/hexes.jsonl')}
        self.alias = {a:k for k,h in self.cells.items() for a in h['aliases']}
        self.centers = json.loads((ROOT/'data/map/stitch.json').read_text())['centers']
        if (self.xy.keys() != self.cells.keys() or self.xy.keys() != self.centers.keys()
                or len(set(self.xy.values())) != len(atlas)):
            raise ValueError('Geometry, records or registered centers do not match')
        self.marks = defaultdict(list)
        self.excluded = []
        self.counts = Counter()
        self.missing = []
        paths = [Path('data/features', k+'.jsonl') for k in ('points','routes','relief')]
        paths.extend(sorted(p.relative_to(ROOT) for p in (ROOT/'data/features/observations').glob('*.jsonl')))
        for path in paths:
            if not (ROOT/path).exists():
                self.missing.append(str(path))
                continue
            for ref, row in rows(path):
                self.counts[str(path)] += 1
                a, b = [self.alias.get(k,k) for k in (row['hex'], row['to'])]
                kind = row['kind']
                reason = QUARANTINE.get(path.name)
                if a not in self.cells or (b is not None and (
                        b not in self.cells[a]['neighbors'].values()
                        or a not in self.cells[b]['neighbors'].values()
                        or not math.isclose(math.dist(self.xy[a],self.xy[b]), PITCH))):
                    reason = 'Invalid address or nonreciprocal side'
                elif row['status'] not in ('observed','candidate','disputed'):
                    reason = 'Unknown status'
                elif kind not in (POINTS if b is None else (*SIDES,*ROUTES,'transport_unknown')):
                    reason = 'Unmapped kind or endpoint shape'
                if reason:
                    self.excluded.append(dict(ref=ref, reason=reason, record=row))
                    continue
                if b and b < a:
                    a,b = b,a
                self.marks[a,b,kind].append(dict(row, ref=ref))
        # Summary-table flags describe a place, not precise printed positions.
        # Preserve in lookups, never silently promote them to observed symbols.
        self.names = {k:h['name'] for k,h in self.cells.items() if h['name']}
        for (a,b,kind), evidence in self.marks.items():
            for row in evidence:
                if not b and row.get('name'):
                    self.names.setdefault(a, row['name'])

    def resolve(self, key):
        key = self.alias.get(key.upper(),key.upper())
        if key not in self.cells:
            raise ValueError(f'Unknown hex {key}')
        return key

    def window(self, key, radius):
        if not 0 <= radius <= 12:
            raise ValueError('radius must be 0–12 hexes')
        x,y = self.xy[key]
        w,h = 110 + radius*189, 120 + radius*163
        keys = {k for k,(a,b) in self.xy.items() if abs(a-x)<w+94 and abs(b-y)<h+R}
        return keys, (x-w,y-h,2*w,2*h)

    def packet(self, keys):
        return dict(hexes=[self.cells[k] for k in sorted(keys)],
                    records=[row for (a,b,_),items in self.marks.items()
                             if a in keys or b in keys for row in items],
                    excluded=[item for item in self.excluded if any(
                        self.alias.get(k,k) in keys for k in (item['record']['hex'],item['record']['to']))],
                    source='source/CampaignNorthAfrica.pdf', registration='data/map/stitch.json',
                    warning='Provisional. Unrecorded features are unknown. Edge records include adjacent endpoints.')

    def export(self, key, radius, folder, side=None):
        if side and side not in self.cells[key]['neighbors'].values():
            raise ValueError('Side must be a neighbor of the center')
        keys, box = self.window(key,radius)
        folder.mkdir(parents=True,exist_ok=True)
        source = stitch_crop.crop(key,radius)
        source.save(folder/'source.png')
        labeled(source,self.centers,key,side).save(folder/'labeled.png')
        packet = self.packet(keys)
        packet.update(center=key, radius=radius, side=side, mosaic_center=self.centers[key])
        (folder/'records.json').write_text(json.dumps(packet,indent=2)+'\n')
        (folder/'reconstructed.svg').write_text(self.svg(keys,box))

    def report(self):
        terrains = Counter(h['terrain'] for h in self.cells.values())
        by_kind = Counter(kind for a,b,kind in self.marks)
        statuses = Counter(status(items) for items in self.marks.values())
        all_edges = {tuple(sorted((a,b))) for a,h in self.cells.items() for b in h['neighbors'].values()}
        point_keys = {a for a,b,_ in self.marks if not b}
        drawn_edges = {(a,b) for a,b,_ in self.marks if b}
        legend = {kind:terrains[kind]+by_kind[kind] for kind in LEGEND}
        return dict(scope='Provisional extraction only. Counts are projected marks. Zero means unrepresented, never checked absent.',
                    geometry=len(self.xy), names=len(self.names), terrain=dict(terrains),
                    terrain_method=Counter(h['terrain_method'] for h in self.cells.values()),
                    terrain_disagreements={k:h['terrain_disagreement'] for k,h in self.cells.items()
                                           if h['terrain_disagreement']},
                    input_records=self.counts, missing_inputs=self.missing,
                    included_records=sum(map(len,self.marks.values())), unique_marks=len(self.marks),
                    duplicate_groups=[list(row['ref'] for row in rows) for rows in self.marks.values() if len(rows)>1],
                    projected_status=statuses, projected_kinds=by_kind,
                    disputed=[row for items in self.marks.values() for row in items if row['status']=='disputed'],
                    legend_p188=legend, represented=sum(bool(n) for n in legend.values()),
                    missing_categories=[kind for kind,n in legend.items() if not n],
                    gaps=dict(cells_without_point=len(self.cells)-len(point_keys), total_sides=len(all_edges),
                              sides_without_marks=len(all_edges-drawn_edges)),
                    exclusions=['relief-leads.jsonl is an ink search index',
                                'Off-map boxes have no axial address',
                                'Place summary flags do not locate printed symbols'],
                    excluded_records=self.excluded)

    def svg(self, keys=None, box=None):
        if keys is None:
            keys = self.xy.keys()
            xx, yy = zip(*self.xy.values())
            box = min(xx)-100,min(yy)-115,max(xx)-min(xx)+200,max(yy)-min(yy)+230
        view = ' '.join(f'{n:.3f}' for n in box)
        out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}" font-family="Arial,sans-serif" text-anchor="middle">',
               '<title>Unverified map transcription · faded marks are candidates · magenta means disputed · blanks unknown</title>',
               f'<defs><path id="cell" d="M0 {-R}l94 {R/2}v{R}l-94 {R/2} -94 {-R/2}v{-R}Z" stroke="#776c54" stroke-width="2"/></defs>']
        points = defaultdict(list)
        for key in sorted(keys):
            h = self.cells[key]
            x,y = self.xy[key]
            out.append(f'<use href="#cell" id="{key}" x="{x:g}" y="{y:.3f}" fill="{FILLS[h["terrain"]]}"><title>{key} · {h["terrain"]} · {h["terrain_method"]}</title></use>')
        edges = defaultdict(list)
        for (a,b,kind),items in self.marks.items():
            if a in keys or b in keys:
                if b:
                    edges[a,b,kind in SIDES].append((kind,items))
                else:
                    points[a].append((kind,items))
        for (a,b,along),marks in edges.items():
            x,y = self.xy[a]
            u,v = self.xy[b]
            angle = math.degrees(math.atan2(v-y,u-x)) + (90 if along else 0)
            half = R/2 if along else PITCH/2
            for i,(kind,items) in enumerate(marks):
                offset = (i-(len(marks)-1)/2)*16
                out.append(group(kind,items,f'translate({(x+u)/2:g} {(y+v)/2:.3f}) rotate({angle:g}) translate(0 {offset:g})'))
                line = f'<path d="M{-half:g} 0H{half:g}"'
                dash = ' stroke-dasharray="15 9"' if kind.startswith('unfinished') or kind=='track' else ''
                if kind in SIDES:
                    width = 16 if kind in ('major_river','escarpment','ridge') else 8
                    out.append(f'{line} stroke-width="{width}"/>')
                elif 'railroad' in kind:
                    out.extend([f'{line} stroke-width="5"{dash}/>',
                                f'{line} stroke-width="20" stroke-dasharray="4 20"/>'])
                elif kind.endswith('road'):
                    out.extend([f'{line} stroke-width="12"{dash}/>',
                                f'{line} stroke="#fff3ca" stroke-width="5"{dash}/>'])
                elif kind=='transport_unknown':
                    out.append(f'{line} stroke-width="6" stroke-dasharray="4 9"/>')
                else:
                    out.append(f'{line} stroke-width="6"{dash}/>')
                out.append('</g>')
        for key in sorted(keys):
            x,y = self.xy[key]
            h = self.cells[key]
            out.append(f'<g transform="translate({x:g} {y:.3f})" fill="#233b40" stroke="#fff6da" stroke-width="5" paint-order="stroke">')
            if h['terrain_disagreement']:
                out.append('<text x="-62" y="-28" fill="#ad1457" font-size="30">!</text>')
            out.append(f'<text y="-34" font-size="21">{key}</text>')
            for i,(kind,items) in enumerate(points[key]):
                offset = (i-(len(points[key])-1)/2)*42
                out.append(group(kind,items,f'translate({offset:g} 4)'))
                out.append(f'<circle r="18" fill="#fffae5" stroke-width="3"/><text y="8" font-size="23" font-weight="bold" stroke="none" fill="currentColor">{POINTS[kind]}</text></g>')
            if key in self.names:
                name = self.names[key]
                size = min(24,260/len(name))
                out.append(f'<text y="50" font-weight="bold" font-size="{size:.1f}">{escape(name)}</text>')
            out.append('</g>')
        return '\n'.join(out+['</svg>'])+'\n'


def status(items):
    return next(s for s in ('disputed','observed','candidate') if any(i['status']==s for i in items))


def group(kind,items,transform):
    state = status(items)
    color = SIDES.get(kind,'#086699' if 'railroad' in kind else '#253945')
    if state=='disputed':
        color = '#b30958'
    opacity = '.52' if state=='candidate' else '1'
    refs = escape(', '.join(i['ref'] for i in items))
    return (f'<g data-kind="{kind}" data-status="{state}" transform="{transform}" '
            f'stroke="{color}" color="{color}" opacity="{opacity}">'
            f'<title>{kind} · {state} · {refs}</title>')


def uri(data, mime):
    return f'data:image/{mime};base64,'+base64.b64encode(data).decode('ascii')


def comparison(index, report):
    tabs, panels = [], []
    for n,(title,key) in enumerate(SAMPLES):
        keys,box = index.window(key,1)
        source = BytesIO()
        stitch_crop.crop(key,1).save(source,format='WEBP',quality=94)
        original = uri(source.getvalue(),'webp')
        redraw = uri(index.svg(keys,box).encode(),'svg+xml')
        tabs.append(f'<button aria-pressed="{str(n==0).lower()}" onclick="selectArea({n})">{title}</button>')
        h = index.cells[key]
        label = ' / '.join([key]+h['aliases'])
        page = ' · '.join(f'p{p}' for p in h['pages'] if p>=188)
        # Count marks touching a visible center, excluding clipped margin cells.
        inside = {k for k in keys if box[0]<=index.xy[k][0]<=box[0]+box[2]
                  and box[1]<=index.xy[k][1]<=box[1]+box[3]}
        marks = [(kind,status(items)) for (a,b,kind),items in index.marks.items() if a in inside or b in inside]
        totals = Counter(s for _,s in marks)
        counts = ' · '.join(f'{totals[s]} {s}' for s in ('observed','candidate','disputed'))
        layers = ', '.join(f'{k.replace("_"," ")} × {v}' for k,v in sorted(Counter(k for k,_ in marks).items()))
        notes = {'C4807':'Check the anchor against the settlement address and compare the rail and road exits.',
                 'E1829':'Check the Nile banks and road crossings. The initial Nile batch is quarantined for misplaced readings.',
                 'B1901':'Compare the diagonal track across the overlap. The mosaic retains the eastern address.',
                 'M0305':'The M addresses are local references. Check the airfield symbols against the unnumbered inset.',
                 'A0106':'Compare the green bands with the marked sides. The source cuts off at the southern sheet margin.'}
        panels.append(f'''<section {'hidden' if n else ''}>
<div class="byline"><strong>{label}</strong> · {page} &nbsp; / &nbsp; {counts}</div>
<div class="pair"><figure><figcaption>A &nbsp; Printed scan</figcaption><img src="{original}" alt="{title} source"></figure>
<figure><figcaption>B &nbsp; Record reconstruction</figcaption><img src="{redraw}" alt="{title} from data"></figure></div>
<p>{notes[key]}</p><small>Marks touching centers in view &nbsp;·&nbsp; {layers or 'None recorded'}</small>
</section>''')
    missing = ', '.join(k.replace('_',' ') for k in report['missing_categories'])
    return f'''<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Map evidence · print comparison</title>
<style>
:root {{color-scheme:light dark;--accent:light-dark(#006557,#81ded1);--muted:light-dark(#525e61,#b2babc);
--line:light-dark(#d6dfdc,#465453);--tint:light-dark(#e2f1eb,#193c38)}}
body {{background:transparent;margin:0;color:var(--text-primary,light-dark(#1f3031,#ecf1ef));font:15px/1.45 system-ui,sans-serif}}
h1 {{font:600 26px/1.15 Georgia,serif;margin:6px 0 8px}} p {{margin:9px 0}}
small,.byline {{display:block;color:var(--muted);font-size:13px}} strong {{color:var(--accent)}}
nav {{display:flex;gap:5px;flex-wrap:wrap;margin:15px 0 10px}}
button {{font:600 13px system-ui;color:inherit;border:1px solid var(--line);border-radius:7px;background:transparent;padding:7px 11px;cursor:pointer}}
button[aria-pressed=true] {{color:var(--accent);background:var(--tint);border-color:var(--accent)}}
.pair {{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin:10px 0}}
figure {{margin:0}} img {{display:block;width:100%;border-radius:6px;background:#eeeae0}}
figcaption {{font-weight:600;font-size:13px;margin-bottom:5px}}
footer {{margin:15px 0 0;border-top:1px solid var(--line);padding:10px 0}} footer p {{font-size:14px}}
@media(max-width:510px) {{.pair {{grid-template-columns:1fr}} button {{padding:7px 8px}}}}
</style>
<small>PDF 188–192 &nbsp; / &nbsp; SOURCE REVIEW</small><h1>North Africa map comparison</h1>
<small>Same center and nominal scale. Regular hexes simplify distorted print and mixed terrain.</small>
<nav aria-label="Inspection area">{''.join(tabs)}</nav>{''.join(panels)}
<footer><strong>Reading the reconstruction</strong>
<p>Dark marks are observations. Faded marks are candidates. Magenta marks and ! flag disputes. Terrain fills are estimates. Missing marks remain unknown.</p>
<small>Double line · road &nbsp; / &nbsp; dashes · track &nbsp; / &nbsp; blue ties · rail &nbsp; / &nbsp; dots · uncertain route. Broken road or rail strokes suggest unfinished construction.</small>
<p>{' &nbsp; · &nbsp; '.join(f'{symbol} {k.replace("_"," ")}' for k,symbol in POINTS.items())}</p>
<strong>Whole board · provisional</strong>
<p>{len(index.cells):,} cells · {len(index.marks):,} distinct marks · {len(index.excluded):,} excluded readings · {report["represented"]}/{len(LEGEND)} key categories drawn.</p>
<small>Unrepresented here — {missing}. No independent sign-off. Off-map boxes are separate from this grid.</small></footer>
<script>function selectArea(i){{
document.querySelectorAll('section').forEach((s,n)=>s.hidden=n!==i)
document.querySelectorAll('button').forEach((b,n)=>b.setAttribute('aria-pressed',n===i))
}}</script></html>
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('hex',nargs='?')
    parser.add_argument('--radius',type=int,default=1)
    parser.add_argument('--side')
    parser.add_argument('--export',type=Path)
    args = parser.parse_args()
    index = Index()
    if args.hex:
        try:
            key = index.resolve(args.hex)
            if args.export:
                side = index.resolve(args.side) if args.side else None
                index.export(key,args.radius,args.export,side)
            elif args.side:
                parser.error('--side requires --export')
            else:
                print(json.dumps(index.packet({key}),indent=2))
        except ValueError as exc:
            parser.error(str(exc))
    elif args.export or args.side:
        parser.error('Supply a hex for a region export')
    else:
        report = index.report()
        if index.missing:
            parser.error(f'Missing feature inputs {index.missing}')
        (ROOT/'assets/map/reconstructed.svg').write_text(index.svg())
        (ROOT/'data/features/coverage.json').write_text(json.dumps(report,indent=2)+'\n')
        (ROOT/'visualization/map-review.html').write_text(comparison(index,report))


if __name__=='__main__':
    main()
