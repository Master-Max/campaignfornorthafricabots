"""Keep the campaign.* CLI and import names across the archive's source areas.

Python searches these sibling directories on demand. A data-only checkout
needs just this package, game/ and the relevant records under data/.
"""

from pathlib import Path

_root = Path(__file__).resolve().parent.parent
__path__.extend(str(_root / area) for area in ("game", "ingestion", "visualization"))
