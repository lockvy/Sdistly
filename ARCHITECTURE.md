# Architecture

One Cargo workspace package keeps the public Rust library independent of the command-line renderer. The CLI owns policy for selecting projects, scheduling, validation after writes and exit codes. A separate crate per file format would add publishing overhead without a second consumer.

```mermaid
flowchart TD
 A[CLI arguments] --> B[Locate roots with WalkDir]
 B --> C[One configuration per package]
 C --> D[Rayon worker pool]
 D --> E[VCS client and tracked index]
 E --> F[Ordered MANIFEST.in decisions]
 F --> G{Mode}
 G --> H[Static estimate]
 G --> I[Existing archive]
 G --> J[Checkout and clean builds]
 J --> I
 I --> K[Compare names and sizes]
 H --> K
 K --> L[Findings and exact include suggestions]
 L --> M{Edit requested?}
 M -->|yes| N[Preview or atomic replace]
 N -->|written| E
 M -->|no| O[Aggregate and render]
```

## Inventory and matching

Git and Mercurial provide NUL-separated paths. Breezy or Bazaar lists versioned files. SVN uses XML working-copy status. Normalization rejects traversal and absolute paths, uses / and applies NFC on macOS. A sorted tree set supports deterministic comparisons and deduplication. Filesystem metadata is read independently so deleted tracked files remain visible. VCS commands operate with the project as their working directory.

The configuration module loads the first matching section, then CLI overrides are applied. Compiled glob sets implement default ignores and generated-file policy. Each ordered directive has its own matcher and hit/change counters. A later decision replaces an earlier one. Rules matching no tracked files can still be useful for generated files.

## Archive path

A buffered tar reader streams gzip data. ZIP uses the library's index plus a central-directory pass that retains duplicate names. Duplicate ZIP sizes reflect the indexed entry. Reported byte totals describe unique member paths, excluding directory entries. Archive checks compare one inventory. Build checks compare missing entries against the clean inventory and unexpected entries against the union. The breakdown describes the clean archive.

## Costs and tradeoffs

For n tracked paths, a archive members and r directives, sorted inventories take O(n log n + a log a) insertion time. Selection takes up to O((n+a)r) glob evaluations plus membership lookups, with path length and pattern complexity affecting each match. Required patterns add one scan per pattern. Memory grows with total pathname bytes, inventories, findings and serialized reports. Archive payloads are not retained. ZIP directory metadata, child process output and exact diffs may still be large.

Single packages run inline. Multiple projects run concurrently and collect in path order. Overlapping parent packages can repeat work. There is no persistent cache. The Windows sibling cache is bounded and lives only during a scan. Explicit fixes reparse proposed text, persist a temporary file in the same directory, verify bytes and invoke analysis again. The write is atomic per file. There is no multi-file transaction.

## Dependency decisions

Clap and clap_complete share argument definitions. Rayon controls parallelism and walkdir drives discovery. VCS-native clients preserve index behavior without gix or a second ignore engine. Globset, toml, serde, serde_json and roxmltree cover the input formats. Tar, flate2 and zip support inventory inspection. Similar and tempfile handle diffs and atomic publishing. Anyhow attaches operational context while structured findings remain serializable. The CLI uses terminal detection and progress lines without a separate spinner or diagnostic framework. Repeated subprocess trials include startup, unlike an in-process microbenchmark. See [dependency notices](THIRD_PARTY_NOTICES.md).
