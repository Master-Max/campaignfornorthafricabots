"""Project scan observations into a graphics-free inventory for source review."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def records(atlas):
    for tile in atlas['hexes']:
        scans = tile['scans']
        pages = [188 + 'ABCDE'.index(s['panel']) for s in scans]
        if 'p73' in tile['sources']:
            pages.append(73)
        yield dict(
            id=tile['id'], aliases=[s['id'] for s in scans if s['id'] != tile['id']],
            neighbors=tile['neighbors'], terrain=tile['terrain'],
            terrain_method=tile['terrain_method'], name=tile.get('name'),
            features=tile.get('features', []), pages=pages,
            synthetic_id=tile.get('synthetic_id', False), review_status='unreviewed',
            terrain_disagreement={s['id']: s['terrain'] for s in scans}
            if len({s['terrain'] for s in scans}) > 1 else None,
        )


def build(root=ROOT):
    data = root / 'data'
    atlas = json.loads((data/'map/atlas.json').read_text(encoding='utf8'))
    path = data / 'semantic/hexes.jsonl'
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open('w', encoding='utf8') as out:
        for item in records(atlas):
            print(json.dumps(item, separators=(',', ':')), file=out)


if __name__ == '__main__':
    build()
