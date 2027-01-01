// The publication file, which `prefig build` finds on disk and a page passes as
// text, and the macros it defines, which are for the host to typeset.

import { afterEach, describe, it, expect } from "vitest";
import { existsSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, join } from "node:path";
import type { BuildResult, HostApi } from "./wasm-types.js";

const HERE = dirname(fileURLToPath(import.meta.url));

interface WasmModule {
    build_from_string(
        format: string,
        source: string,
        publication?: string | null,
    ): unknown;
    set_host_api(api: unknown): void;
}

const labels: HostApi = {
    measure_text: (text) => [text.length * 6, 9, 3],
    translate_text: (text) => text,
    processMath: () =>
        '<svg xmlns="http://www.w3.org/2000/svg" width="1ex" height="1ex" ' +
        'viewBox="0 -1 1 1" style="vertical-align: 0ex"><g/></svg>',
    processBraille: (tex) => tex,
};

const DIAGRAM = `<diagram dimensions="(200,200)" margins="5">
  <coordinates bbox="(0,0,10,10)">
    <line p1="(0,0)" p2="(10,10)"/>
    <point p="(1,1)"><m>x</m></point>
  </coordinates>
</diagram>`;

const GREEN = '<prefigure><line stroke="green"/></prefigure>';
const MACROS =
    "<prefigure><macros>\\newcommand{\\R}{\\mathbb{R}}</macros></prefigure>";

for (const dir of ["pkg", "pkg-native"]) {
    const entry = join(HERE, "..", dir, "prefig_wasm.js");
    const wasm = existsSync(entry)
        ? ((await import(pathToFileURL(entry).href)) as unknown as WasmModule)
        : null;

    (wasm ? describe : describe.skip)(`publication files [${dir}]`, () => {
        /** Build, recording in order what the engine asks of the host. */
        function build(
            publication?: string | null,
            source = DIAGRAM,
            format = "svg",
        ) {
            const calls: string[] = [];
            wasm!.set_host_api({
                ...labels,
                addMacros: (macros) => void calls.push(`macros ${macros}`),
                processMath: (tex) => {
                    calls.push(`math ${tex}`);
                    return labels.processMath(tex);
                },
                processBraille: (tex) => {
                    calls.push(`braille ${tex}`);
                    return tex;
                },
                log: (level, message) => void calls.push(`${level} ${message}`),
            } satisfies HostApi);
            const { svg } = wasm!.build_from_string(
                format,
                source,
                publication,
            ) as BuildResult;
            return { svg, calls };
        }

        afterEach(() => wasm!.set_host_api(labels));

        it("applies its settings", () => {
            expect(build(GREEN).svg).toContain('stroke="green"');
            expect(build().svg).not.toContain('stroke="green"');
        });

        it("reads one with a namespace, as PreTeXt writes it", () => {
            const { svg } = build(
                '<?xml version="1.0" encoding="UTF-8"?>\n' +
                    GREEN.replace(
                        "<prefigure>",
                        '<prefigure xmlns="https://prefigure.org">',
                    ),
            );
            expect(svg).toContain('stroke="green"');
        });

        it("may be left out or empty", () => {
            for (const none of [undefined, null, "", "\n"]) {
                expect(build(none).svg).toMatch(/^<svg/);
            }
        });

        it("says when it is not well-formed", () => {
            expect(() => build("<prefigure><line></prefigure>")).toThrow(
                /^PreFigure publication file is not well-formed XML: /,
            );
        });

        if (dir === "pkg") {
            it("hands its macros to the host before any label", () => {
                const macros = "macros \\newcommand{\\R}{\\mathbb{R}}";
                expect(build(MACROS).calls).toEqual([macros, "math x"]);
                expect(build(MACROS, DIAGRAM, "tactile").calls).toEqual([
                    macros,
                    "braille x",
                ]);
            });

            it("hands over the macros of <templates> too", () => {
                const source = DIAGRAM.replace(
                    "<coordinates ",
                    "<templates><macros>\\def\\a{b}</macros></templates><coordinates ",
                );
                expect(build(null, source).calls).toEqual([
                    "macros \\def\\a{b}",
                    "math x",
                ]);
            });

            it("still builds for a host that takes no macros", () => {
                wasm!.set_host_api(labels);
                const { svg } = wasm!.build_from_string(
                    "svg",
                    DIAGRAM,
                    MACROS,
                ) as BuildResult;
                expect(svg).toMatch(/^<svg/);
            });
        } else {
            it("warns that RaTeX ignores macros, if there are any", () => {
                expect(build(MACROS).calls).toEqual([
                    "warning The RaTeX math engine does not support <macros>, so they are ignored",
                ]);
                expect(
                    build("<prefigure><macros>\n</macros></prefigure>").calls,
                ).toEqual([]);
            });
        }
    });
}
