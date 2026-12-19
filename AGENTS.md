# Working in this repository

Keep all deliverables in the T3 UI. Never use ChatGPT Pages or send chatgpt.com document links. Show visuals inline in T3 and link files through the T3 file viewer.

Start with [the task router](docs/index.md) and the current gate in [the work queue](docs/backlog.md). Use `.venv/bin/python -m campaign.lookup` for focused evidence. Read the relevant case, addenda and source page before editing. Keep identifiers as strings. Follow the [extraction workflow](ingestion/README.md) and [source register](ingestion/sources.md) for provenance and rebuilds. Use [game records](game/README.md) for semantic queries, [visualization](visualization/README.md) for source comparisons and [engine](engine/README.md) for planning only. Preserve the stable source, data and asset paths.

Always assign all implementation work to subagents, including searches and documentation. The lead coordinates ownership and verification, records acceptance and ensures completed changes are pushed regularly to the public repository. A separate reviewer checks the source independently. Assigned workers stay within their delegated scope. Preserve the original PDF, disagreements, source references and review status. Commit locally.

Use Terra by default for high-volume manual inspection and labelling in every domain. Divide each batch into small, independent source packets. Use Luna for small, bounded checks. Reserve Astra at high reasoning effort for small method studies and difficult adjudication when needed. Follow the [review assignment guide](docs/review-assignments.md).

Do not begin game execution, simulation, gameplay visualization or bots until the entire core rules and game data have been extracted and independently verified and the applicable gates have been accepted. Source comparisons, document tooling and archive integrity checks support that review.
