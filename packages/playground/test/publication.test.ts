import { createStore } from "easy-peasy";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import type { PrefigBrowserApi } from "../src/worker/compat-api";

/** Stands in for the compilers in the worker, and records what they are given. */
const compile = vi.hoisted(() => vi.fn());

vi.mock("../src/worker?worker", () => ({ default: class {} }));
vi.mock("comlink", () => {
    const compiler = {
        compile,
        init: async () => {},
        version: async () => "0.0.0",
    };
    return {
        wrap: () => ({
            compiler,
            wasmMathjaxCompiler: compiler,
            wasmRatexCompiler: compiler,
        }),
    };
});

const GREEN = '<prefigure><graph stroke="green"/></prefigure>';

async function makeStore(search = "") {
    vi.stubGlobal("window", { location: { search, href: "http://x/" } });
    vi.resetModules();
    const { playgroundModel } = await import("../src/state/model");
    return createStore(playgroundModel);
}

describe("The publication file in the playground", () => {
    beforeEach(() => {
        compile.mockReset();
        compile.mockResolvedValue({
            svg: "<svg/>",
            annotations: "",
            messages: [],
        });
    });

    it("starts as the one a new project gets", async () => {
        const store = await makeStore();
        expect(store.getState().publication).toMatch(/^<prefigure>/);
        expect(store.getState().publication).toContain("<macros>");
    });

    it("goes to the compiler, and the diagram compiles again when it changes", async () => {
        const store = await makeStore();
        await store.getActions().compile();
        expect(store.getState().needsCompile).toBe(false);

        store.getActions().setPublication(GREEN);
        expect(store.getState().needsCompile).toBe(true);
        await vi.waitFor(
            () => expect(store.getState().needsCompile).toBe(false),
            3000,
        );
        expect(compile.mock.lastCall![3]).toBe(GREEN);
    });

    it("comes with a shared link that has one", async () => {
        const { encodeSourceForQueryParam: encode } =
            await import("../src/utils/source-query-param");
        const shared = await makeStore(
            `?s=${encode("<diagram/>")}&p=${encode(GREEN)}`,
        );
        expect(shared.getState().source).toBe("<diagram/>");
        expect(shared.getState().publication).toBe(GREEN);

        const without = await makeStore(`?s=${encode("<diagram/>")}`);
        expect(without.getState().publication).toMatch(/^<prefigure>/);
        expect(without.getState().publication).not.toBe(GREEN);
    });
});

describe("TeX macros in the browser", () => {
    let api: PrefigBrowserApi;
    beforeAll(async () => {
        const module = await import("../src/worker/compat-api");
        api = new module.PrefigBrowserApi();
        await api.initFinished;
    }, 60_000);
    beforeEach(() => api.startBuild([]));

    /** How many glyphs a label is drawn with, or 0 if it has an error. */
    const glyphs = (svg: string) =>
        /data-mml-node="merror"/.test(svg)
            ? 0
            : (svg.match(/<use /g)?.length ?? 0);

    it("are defined for visual and tactile labels", () => {
        const defined = "\\newcommand{\\half}[1]{\\frac{#1}{2}}";
        const written = {
            svg: glyphs(api.processMath("\\frac{x}{2}")),
            braille: api.processBraille("\\frac{x}{2}"),
        };
        expect(glyphs(api.processMath("\\half{x}"))).toBe(0);
        api.addMacros(defined);
        expect(api.messages).toEqual([]);
        expect(written.svg).toBeGreaterThan(0);
        expect(glyphs(api.processMath("\\half{x}"))).toBe(written.svg);
        expect(api.processBraille("\\half{x}")).toBe(written.braille);
    });

    it("can be the ones PreTeXt always writes, and use AMS commands", () => {
        api.addMacros(`
\\DeclareMathOperator{\\rank}{rank}
\\newcommand{\\lt}{<}
\\newcommand{\\gt}{>}
\\newcommand{\\amp}{&}
`);
        expect(api.messages).toEqual([]);
        const written = glyphs(api.processMath("\\operatorname{rank} A < 3"));
        expect(written).toBeGreaterThan(0);
        expect(glyphs(api.processMath("\\rank A \\lt 3"))).toBe(written);
    });

    it("are forgotten by the next build", () => {
        api.addMacros("\\newcommand{\\R}{\\mathbb{R}}");
        expect(glyphs(api.processMath("\\R"))).toBe(1);
        api.startBuild([]);
        expect(glyphs(api.processMath("\\R"))).toBe(0);
        // But not the letters they are written with.
        expect(glyphs(api.processMath("\\mathbb{R}"))).toBe(1);
    });

    it("may be blank, as in the template", () => {
        api.addMacros("\n\n  ");
        expect(api.messages).toEqual([]);
    });

    it("say what is wrong with them", () => {
        api.addMacros("\\newcommand{\\R}{\\mathbb{R}");
        expect(api.messages).toEqual([
            {
                level: "error",
                text: expect.stringMatching(/^Error in <macros>: ./),
            },
        ]);
    });
});
