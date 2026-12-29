// Data files and log messages, the two things the wasm build gets from and gives
// to its host besides labels. There is no file system in the browser, so
// `<read>` and `<image>` ask the host's `readFile`; and there is no terminal, so
// what the engine logs goes to the host's `log`.

import { afterEach, describe, it, expect } from "vitest";
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { dirname, join } from "node:path";
import type { BuildResult, HostApi } from "./wasm-types.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const EXAMPLES = join(HERE, "..", "..", "tests", "examples");

interface WasmModule {
    build_from_string(format: string, source: string): unknown;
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

const diagram = (body: string) =>
    `<diagram dimensions="(200,200)" margins="5">${body}</diagram>`;

const SCATTER = diagram(`
  <read filename="points.csv" name="points"/>
  <coordinates bbox="(0,0,10,10)">
    <scatter data="points" x="a" y="b"/>
  </coordinates>`);

/** A picture, then a rectangle, which PreFigure leaves out if the picture fails. */
const picture = (source: string) =>
    diagram(`
  <coordinates bbox="(0,0,10,10)">
    <image source="${source}" lower-left="(1,1)" dimensions="(3,3)">
      <circle center="(0,0)" radius="1"/>
    </image>
    <rectangle at="after" lower-left="(5,5)" dimensions="(1,1)"/>
  </coordinates>`);

for (const dir of ["pkg", "pkg-native"]) {
    const entry = join(HERE, "..", dir, "prefig_wasm.js");
    const wasm = existsSync(entry)
        ? ((await import(pathToFileURL(entry).href)) as unknown as WasmModule)
        : null;

    (wasm ? describe : describe.skip)(`files and messages [${dir}]`, () => {
        /** Build `source` with these files, recording what the engine asks for and logs. */
        function build(
            source: string,
            files: Record<string, string | Uint8Array> = {},
            format = "svg",
        ) {
            const asked: string[] = [];
            const logged: string[] = [];
            wasm!.set_host_api({
                ...labels,
                readFile: (name: string) => {
                    asked.push(name);
                    return files[name];
                },
                log: (level: string, message: string) => {
                    logged.push(`${level}: ${message}`);
                },
            } satisfies HostApi);
            const { svg } = wasm!.build_from_string(
                format,
                source,
            ) as BuildResult;
            return {
                svg,
                asked,
                logged,
                points: svg.match(/<circle/g)?.length ?? 0,
            };
        }

        afterEach(() => wasm!.set_host_api(labels));

        it("plots a table the host supplies, as text or as bytes", () => {
            const csv = "a,b\n1,1\n2,4\n3,9\n";
            for (const contents of [csv, new TextEncoder().encode(csv)]) {
                const { points, asked, logged } = build(SCATTER, {
                    "points.csv": contents,
                });
                expect(points).toBe(3);
                expect(asked).toEqual(["points.csv"]);
                expect(logged).toEqual([]);
            }
        });

        it("plots the example that reads a table", () => {
            const folder = join(EXAMPLES, "uses_external_data");
            const { points, logged } = build(
                readFileSync(join(folder, "read_scatter.xml"), "utf8"),
                {
                    "input.csv": readFileSync(
                        join(folder, "data", "input.csv"),
                        "utf8",
                    ),
                },
            );
            expect(points).toBeGreaterThan(0);
            expect(logged).toEqual([]);
        });

        it("says which table is missing", () => {
            const { points, logged } = build(SCATTER);
            expect(points).toBe(0);
            expect(logged[0]).toBe(
                "error: Unable to read the data file points.csv",
            );
        });

        it("says when a table is not text", () => {
            const { logged } = build(SCATTER, {
                "points.csv": new Uint8Array([0x61, 0xff, 0xfe]),
            });
            expect(logged[0]).toBe(
                "error: The data file points.csv is not UTF-8 text",
            );
        });

        it("embeds a picture the host supplies", () => {
            const { svg, asked, logged } = build(picture("dot.png"), {
                "dot.png": new Uint8Array([1, 2, 3]),
            });
            expect(asked).toEqual(["dot.png"]);
            expect(svg).toContain('href="data:image/png;base64,AQID"');
            expect(svg).toContain("after");
            expect(logged).toEqual([]);
        });

        it("embeds an SVG the host supplies", () => {
            const { svg, logged } = build(picture("dot.svg"), {
                "dot.svg":
                    '<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><ellipse rx="4"/></svg>',
            });
            expect(svg).toContain("<ellipse");
            expect(logged).toEqual([]);
        });

        it("says which picture is missing", () => {
            const { logged } = build(picture("dot.png"));
            expect(logged).toEqual([
                expect.stringMatching(/^error: .*image.*dot\.png/),
            ]);
        });

        it("doesn't ask for a picture in a tactile build, which draws what replaces it", () => {
            const { asked } = build(picture("dot.png"), {}, "tactile");
            expect(asked).toEqual([]);
        });

        it("sends warnings and errors, and nothing less", () => {
            const { logged } = build(
                diagram(
                    '<definition>a=1</definition><nonsense/><line annotate="true"/>',
                ),
            );
            expect(logged).toContain("error: Unknown element tag: nonsense");
            expect(logged.some((line) => line.startsWith("warning: "))).toBe(
                true,
            );
            expect(
                logged.every((line) => /^(error|warning): /.test(line)),
            ).toBe(true);
        });

        it("treats a host that throws as one without the file", () => {
            wasm!.set_host_api({
                ...labels,
                readFile: () => {
                    throw new Error("no");
                },
            });
            const { svg } = wasm!.build_from_string(
                "svg",
                SCATTER,
            ) as BuildResult;
            expect(svg).toMatch(/^<svg/);
        });

        it("still builds for a host that offers neither", () => {
            wasm!.set_host_api(labels);
            const { svg } = wasm!.build_from_string(
                "svg",
                SCATTER,
            ) as BuildResult;
            expect(svg).toMatch(/^<svg/);
        });
    });
}
