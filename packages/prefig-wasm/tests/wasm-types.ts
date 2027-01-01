// Shared types for the wasm test suites. The generated pkg types
// (`pkg/prefig_wasm.d.ts`) declare `build_from_string` as returning `any` and
// `set_host_api` as taking `any`; these give the tests concrete shapes to work
// against.

/** The host object PreFigure's wasm build calls (a stand-in for the
 * playground's `PrefigBrowserApi`; see packages/playground/src/worker/compat-api.ts). */
export interface HostApi {
    /** [width, ascent, descent] of typeset `text` in the CSS `fontString`. */
    measure_text(text: string, fontString: string): [number, number, number];
    /** `text` translated to a Braille string. */
    translate_text(text: string, typeform: number[]): string;
    /** TeX `expression` rendered to an SVG (MathJax `<mjx-container>`/`<svg>`). */
    processMath(expression: string): string;
    /** TeX `expression` translated to Braille (via MathML). */
    processBraille(expression: string): string;
    /** Receives the TeX macros of the publication file or `<templates>`, before
     * any label that may use them is rendered. A host without this has no macros. */
    addMacros?(macros: string): void;
    /** The file a diagram names in `<read filename>` or `<image source>`, or
     * nothing if there is no such file. A host without data files can leave it out. */
    readFile?(name: string): string | Uint8Array | null | undefined;
    /** Receives the errors and warnings PreFigure logs. Optional. */
    log?(level: "error" | "warning", message: string): void;
}

/** The `{ svg, annotations }` object `build_from_string` returns. */
export interface BuildResult {
    svg: string;
    annotations: string | null;
}
