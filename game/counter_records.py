"""Generate a graphics-free inventory with one record per physical counter."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'data/semantic/counters.jsonl'


def records(index):
    for row in index['counters']:
        record = {key: row[key] for key in ('id', 'section', 'side', 'faction', 'kind')}
        record.update(guide_page=91+(row['section']-1)//2, confidence=index['semantic_confidence'],
                      review_status='unreviewed')
        for side in ('front', 'back'):
            face = row[side]
            record[side] = (dict(page=face['page'], label=face.get('label', row['label']))
                            if face else None)
        if "face_evidence" in row:
            record["face_evidence"] = row["face_evidence"]
        yield record


def build():
    source = json.loads((ROOT / 'data/counters/index.json').read_text())
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open('w', encoding='utf-8') as file:
        for record in records(source):
            file.write(json.dumps(record, separators=(',', ':'), ensure_ascii=False)+'\n')


if __name__ == '__main__':
    build()
