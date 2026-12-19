"""Index the supplied scan and materialize independent working PDFs."""
import argparse
import hashlib
import json
from pathlib import Path

import pymupdf

DIGEST = '836c14949c4fef1b066043e19a570256b22598d8ae2948d26844b949f53b60a5'
STARTS = {
    1: 'land-contents', 4: 'land', 47: 'credits', 48: 'air-logistics-contents',
    50: 'air', 66: 'logistics', 70: 'reference', 74: 'logistics-continued',
    76: 'scenarios', 89: 'campaign-notes', 91: 'counter-guides',
    96: 'common-charts', 112: 'commonwealth-charts', 144: 'axis-charts',
    180: 'logs', 182: 'counters', **{188+i: 'map-'+c for i,c in enumerate('abcde')}
}


def check_source(pdf):
    with pdf.open('rb') as f:
        if hashlib.file_digest(f, 'sha256').hexdigest() != DIGEST:
            raise ValueError('Page ranges are calibrated only for the supplied scan')


def split(pdf, output, index):
    check_source(pdf)
    output.mkdir(exist_ok=True, parents=True)
    chunks = []
    with pymupdf.open(pdf) as doc:
        for start, after in zip(STARTS, [*list(STARTS)[1:], len(doc)+1]):
            key = STARTS[start]
            filename = f'{start:03}-{key}.pdf'
            with pymupdf.open() as part:
                part.insert_pdf(doc, from_page=start-1, to_page=after-2)
                part.save(output / filename)
            chunks.append(dict(category=key, first=start, last=after-1, file=filename))
    index.parent.mkdir(exist_ok=True, parents=True)
    index.write_text(json.dumps(dict(sha256=DIGEST, chunks=chunks), indent=2)+'\n')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('pdf', type=Path)
    parser.add_argument('--output', type=Path, default=Path('build/chunks'))
    parser.add_argument('--index', type=Path, default=Path('data/chunks.json'))
    args = parser.parse_args()
    split(args.pdf, args.output, args.index)
