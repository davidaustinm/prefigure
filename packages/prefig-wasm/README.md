# @prefigure/prefig-wasm

PreFigure (the Rust core) compiled to WebAssembly for use in the browser and
Node. Exposes `build_from_string`, an `Evaluator`, `set_host_api`, and
`version` — the same surface the playground drives.

## Two build variants

The one crate produces two npm packages that differ **only in how math labels
are rendered**. The JavaScript API is identical, so a consumer picks a variant
by which package it installs.

| Variant | Output dir | npm name | Math rendering | Host must provide |
|---|---|---|---|---|
| **MathJax** (default) | `pkg/` | `prefig-wasm` | host `processMath` callback (MathJax in the playground) | `measure_text`, `translate_text`, `processMath`, `processBraille` |
| **native** (RaTeX) | `pkg-native/` | `prefig-wasm-native` | pure-Rust RaTeX (`--features ratex`), **in the wasm module** | `measure_text`, `translate_text` only |

The native variant renders math itself, so the host never needs MathJax or the
speech-rule-engine — the big dependency drops out. That's the reason to pick it.

### What the native variant still needs from the host

It is **not** fully host-free:

- **Plain (non-math) text measurement** still comes from the host `measure_text`
  (canvas `measureText` in the browser) — wasm has no cairo.
- **Braille for tactile math** still comes from the host `translate_text` —
  RaTeX emits SVG glyphs, not Nemeth braille.

So `processMath`/`processBraille` become unused, but a small host is still
required for text metrics and braille.

### What either variant can use from the host

These are optional, and a host without them builds diagrams as before:

- **`addMacros(macros)`** receives the TeX in `<macros>`, from the publication file
  (below) or the diagram's `<templates>`. It is called at most once in a build,
  before the first `processMath` or `processBraille`, and the macros are for the
  labels of that build only. The native variant does not call it: RaTeX has no
  macros, so it logs a warning instead.
- **`readFile(name)`** returns the file a diagram names in `<read filename>` or
  `<image source>`, as a string or a `Uint8Array`, or nothing if there is no such
  file. WebAssembly has no file system, so without it a table or a picture is
  always missing. It is called during `build_from_string`, so it has to answer at
  once: fetch the files first.
- **`log(level, message)`** receives what PreFigure logs, where `level` is
  `"error"` or `"warning"`. PreFigure logs most problems and draws what it can, so
  `build_from_string` returns normally when, say, a file is missing. This is the
  only way to find out.

### Publication files

`build_from_string(format, source, publication)` takes the text of a publication
file, the same `pf_publication.xml` that `prefig build` finds on disk, and applies
its settings to the diagram. Leave it out, or pass an empty string, if there is
none. Text that is not well-formed XML is an error. `<directories>` has no effect:
`readFile` is always asked for the name in the source.

### Styling caveat

RaTeX is **KaTeX-styled**, not MathJax-styled, so the native variant's math
labels look slightly different from the MathJax variant (and from the reference
Python output, which uses MathJax). The two variants therefore do not produce
byte-identical SVGs; only structural output is comparable.

## Building

```sh
npm run build          # MathJax variant -> pkg/     (alias of build:mathjax)
npm run build:native   # native variant  -> pkg-native/
npm run build:all      # both
```

`build:native` passes `--features ratex` to the crate and relabels the generated
`pkg-native/package.json` as `prefig-wasm-native` (see
`scripts/label-native-pkg.mjs`).

## Testing

```sh
npm test        # builds both variants, then runs vitest over both
npm run test:only   # runs vitest against whatever pkg dirs are already built
npm run typecheck   # tsc --noEmit
```

`tests/snapshots.test.ts` runs the whole shared example corpus
(`../tests/examples`) through each built variant and checks the tactile-layout
invariants; a variant whose pkg dir is absent is skipped. A cross-variant test
confirms the two math backends genuinely differ. `tests/files.test.ts` covers
`readFile` and `log`, and `tests/publication.test.ts` covers publication files and
`addMacros`.
