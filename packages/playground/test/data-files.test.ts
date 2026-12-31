import { createStore } from "easy-peasy";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { DataFile } from "../src/worker/data-files";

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

const file = (name: string, text: string): DataFile => ({
    name,
    contents: new TextEncoder().encode(text),
});

async function makeStore() {
    vi.stubGlobal("window", { location: { search: "", href: "http://x/" } });
    const { playgroundModel } = await import("../src/state/model");
    return createStore(playgroundModel);
}

describe("Data files in the playground", () => {
    beforeEach(() => {
        compile.mockReset();
        compile.mockResolvedValue({
            svg: "<svg/>",
            annotations: "",
            messages: [],
        });
    });

    it("are kept in order, a new one replacing an old one of the same name", async () => {
        const store = await makeStore();
        const { addDataFiles, removeDataFile } = store.getActions();
        addDataFiles([file("b.csv", "old"), file("a.csv", "a")]);
        addDataFiles([file("b.csv", "new")]);
        const names = () => store.getState().dataFiles.map((f) => f.name);
        expect(names()).toEqual(["a.csv", "b.csv"]);
        expect(
            new TextDecoder().decode(store.getState().dataFiles[1].contents),
        ).toBe("new");
        removeDataFile("a.csv");
        expect(names()).toEqual(["b.csv"]);
    });

    it("go to the compiler, and the diagram needs compiling again when they change", async () => {
        const store = await makeStore();
        await store.getActions().compile();
        expect(store.getState().needsCompile).toBe(false);

        store.getActions().addDataFiles([file("a.csv", "x\n1\n")]);
        expect(store.getState().needsCompile).toBe(true);

        await store.getActions().compile();
        const [, , files] = compile.mock.lastCall!;
        expect(files.map((f: DataFile) => f.name)).toEqual(["a.csv"]);
        expect(store.getState().needsCompile).toBe(false);
    });

    it("compiles again when a file is added during a compile", async () => {
        const store = await makeStore();
        let finish = (_: unknown) => {};
        compile.mockReturnValueOnce(
            new Promise((resolve) => (finish = resolve)),
        );
        const compiling = store.getActions().compile();
        store.getActions().addDataFiles([file("a.csv", "x\n1\n")]);
        finish({ svg: "<svg/>", annotations: "", messages: [] });
        await compiling;
        await vi.waitFor(() =>
            expect(store.getState().needsCompile).toBe(false),
        );
        const names = compile.mock.calls.map(([, , files]) =>
            files.map((f: DataFile) => f.name),
        );
        expect(names).toEqual([[], ["a.csv"]]);
    });

    it("compiles on its own after a file is added", async () => {
        const store = await makeStore();
        await store.getActions().compile();
        store.getActions().addDataFiles([file("a.csv", "x\n1\n")]);
        expect(store.getState().needsCompile).toBe(true);
        await vi.waitFor(
            () => expect(store.getState().needsCompile).toBe(false),
            3000,
        );
    });

    it("shows what PreFigure reported, until a compile that reports nothing", async () => {
        const store = await makeStore();
        const messages = [
            { level: "error", text: "Unable to read the data file a.csv" },
        ];
        compile.mockResolvedValueOnce({
            svg: "<svg/>",
            annotations: "",
            messages,
        });
        await store.getActions().compile();
        expect(store.getState().messages).toEqual(messages);
        await store.getActions().compile();
        expect(store.getState().messages).toEqual([]);
    });
});
