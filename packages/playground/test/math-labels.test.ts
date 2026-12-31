import { beforeAll, describe, expect, it } from "vitest";
import type { PrefigBrowserApi } from "../src/worker/compat-api";

describe("Math labels in the browser", () => {
    let api: PrefigBrowserApi;
    beforeAll(async () => {
        const module = await import("../src/worker/compat-api");
        api = new module.PrefigBrowserApi();
        await api.initFinished;
    }, 60_000);

    // MathJax keeps these outside the main part of its font.
    it.each(["\\mathbb{R}", "\\mathcal{F}", "\\mathfrak{g}", "\\mathsf{x}"])(
        "can be written with %s",
        (tex) => {
            const svg = api.processMath(tex);
            expect(svg).toMatch(/<path [^>]*d="[^"]/);
            expect(svg).not.toMatch(/merror|<text/);
        },
    );

    it("draw a character that is not in the font as text", () => {
        expect(api.processMath("\\text{Ж}")).toMatch(/<text[^>]*>Ж/);
    });
});
