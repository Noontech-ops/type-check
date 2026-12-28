# type-check

> "It analyzed my college essay and said I write at a 6th grade level"

Privacy-first writing analyzer powered by Rust + WebAssembly. Scores readability, tracks sentence variety, counts passive voice — all computed locally in your browser. Nothing leaves your device.

**[Live Demo](https://noontech-ops.github.io/type-check)**

## Features

- **5 readability indices** — Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog, Coleman-Liau, ARI
- **Real-time analysis** — results update as you type (300ms debounce)
- **Writing quality metrics** — vocabulary richness, sentence variety, passive voice detection, adverb frequency
- **Word frequency** — top 10 most-used words (excluding stop words)
- **Sentence distribution** — visual chart of sentence length variation
- **100% client-side** — zero network requests, full privacy

## Tech

- Rust compiled to WebAssembly via `wasm-pack`
- Syllable counting heuristic for English
- Type-token ratio for vocabulary richness
- Statistical sentence variety (normalized standard deviation)
- ~150-word stop word list for meaningful frequency analysis
