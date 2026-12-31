import { toBraille } from "./liblouis";

// @ts-ignore
import { setupEngine, toSpeech, version } from "speech-rule-engine";
import { mathjax } from "@mathjax/src/mjs/mathjax.js";
import { TeX } from "@mathjax/src/mjs/input/tex.js";
import "@mathjax/src/mjs/input/tex/ams/AmsConfiguration.js";
import "@mathjax/src/mjs/input/tex/newcommand/NewcommandConfiguration.js";
import { SVG } from "@mathjax/src/mjs/output/svg.js";
import { liteAdaptor } from "@mathjax/src/mjs/adaptors/liteAdaptor.js";
import { RegisterHTMLHandler } from "@mathjax/src/mjs/handlers/html.js";
import { SerializedMmlVisitor } from "@mathjax/src/mjs/core/MmlTree/SerializedMmlVisitor.js";
import type { MathDocument } from "@mathjax/src/mjs/core/MathDocument.js";
import type { MmlNode } from "@mathjax/src/mjs/core/MmlTree/MmlNode.js";
import type { BuildMessage, DataFile } from "./data-files";
import "./math-fonts";

/**
 * What labels are written in: `newcommand` is what lets a publication file define
 * macros, and `ams` has much of what those macros are written with, such as
 * `\operatorname` and `\DeclareMathOperator`.
 */
const TEX_PACKAGES = ["base", "ams", "newcommand"];

/**
 * This is the API used by PreFigure when running in the browser. It implements the necessary
 * functions for Prefigure's abstract classes.
 */
export class PrefigBrowserApi {
    readonly mjVersion: string = mathjax.version;
    readonly sreVersion: string = version;
    offscreenCanvas: OffscreenCanvas | null = null;
    ctx: OffscreenCanvasRenderingContext2D | null = null;
    mathDocumentSvg: MathDocument<any, any, any> | null = null;
    mathDocumentMml: MathDocument<any, any, any> | null = null;
    initFinished: Promise<void> = Promise.resolve();
    adaptor = liteAdaptor();
    private svgOutput = new SVG<any, any, any>({
        linebreaks: { inline: false },
    });
    /** The files the current build can read. */
    dataFiles: readonly DataFile[] = [];
    /** What PreFigure has reported during the current build. */
    messages: BuildMessage[] = [];

    constructor() {
        let resolve: Function;
        this.initFinished = new Promise((r) => {
            resolve = r;
        });

        // Everything that needs asynchronous loading should happen in this block.
        (async () => {
            // Needed for MathJax
            RegisterHTMLHandler(this.adaptor);
            this.makeMathDocuments();

            await setupEngine({
                locale: "nemeth",
                modality: "braille",
            });

            // Don't forget to call this otherwise the engine will never be ready!
            resolve!();
        })();
    }

    /**
     * Set up MathJax. The TeX input keeps every macro it is given, so a new one
     * knows none. The output is always the same one, since the parts of the font
     * in `math-fonts.ts` are readied only for the first.
     */
    private makeMathDocuments() {
        const tex = new TeX({ packages: TEX_PACKAGES });
        this.mathDocumentSvg = mathjax.document("", {
            InputJax: tex,
            OutputJax: this.svgOutput,
        });
        this.mathDocumentMml = mathjax.document("", {
            InputJax: tex,
        });
    }

    /**
     * Get ready to build a diagram that can read `dataFiles`. It starts with no
     * macros, whatever the last one had.
     */
    startBuild(dataFiles: readonly DataFile[]) {
        this.dataFiles = dataFiles;
        this.messages = [];
        this.makeMathDocuments();
    }

    /**
     * Define the TeX macros of the publication file, or of the diagram's
     * `<templates>`, for the labels of the current build.
     */
    addMacros(macros: string) {
        if (!this.mathDocumentMml) {
            throw new Error(
                "PrefigBrowserApi not correctly initialized (missing mathDocumentMml)",
            );
        }
        // Both documents share the TeX input, so this defines them for both.
        const node = this.mathDocumentMml.convert(macros, { end: "mathml" });
        // MathJax puts what went wrong in what it typesets, and nobody sees this.
        node.walkTree((child: MmlNode) => {
            const error = child.attributes?.get("data-mjx-error");
            if (error) {
                this.log("error", `Error in <macros>: ${error}`);
            }
        });
    }

    /**
     * The contents of a file the diagram asks for, or `undefined` if there isn't one.
     * Called by the wasm builds. Python reads the files from Pyodide's file system.
     */
    readFile(name: string): Uint8Array | undefined {
        return this.dataFiles.find((file) => file.name === name)?.contents;
    }

    /**
     * Receive an error or a warning that PreFigure logs.
     */
    log(level: BuildMessage["level"], text: string) {
        this.messages.push({ level, text });
    }

    /**
     * Measure the extents of typeset text.
     */
    measure_text(text: string, font_string: string) {
        if (!this.offscreenCanvas) {
            this.offscreenCanvas = new OffscreenCanvas(200, 200);
        }
        if (!this.ctx) {
            this.ctx = this.offscreenCanvas.getContext("2d");
            if (!this.ctx) {
                throw new Error("Failed to create canvas context");
            }
        }
        // XXX replace this with proper data from `font_data`
        this.ctx.font = font_string;

        const tm = this.ctx.measureText(text);
        console.log("Measured text", text, tm);
        return [
            tm.width,
            tm.actualBoundingBoxAscent,
            tm.actualBoundingBoxDescent,
        ];
    }

    /**
     * Translate text to Braille.
     */
    translate_text(text: string, _typeform: number[]): string {
        return toBraille(text, { mode: "unicode", contracted: true });
    }

    processMath(expression: string): string {
        if (!this.mathDocumentSvg) {
            throw new Error(
                "PrefigBrowserApi not correctly initialized (missing mathDocumentSvg)",
            );
        }

        const node = this.mathDocumentSvg.convert(expression, {
            display: false,
        });
        const result = this.adaptor.outerHTML(node);
        return result;
    }

    processBraille(expression: string): string {
        if (!this.mathDocumentMml) {
            throw new Error(
                "PrefigBrowserApi not correctly initialized (missing mathDocumentMml)",
            );
        }

        const mathNode = this.mathDocumentMml.convert(expression, {
            display: true, // Set to false for inline math
            end: "mathml", // Produce MathML output
        });

        const visitor = new SerializedMmlVisitor();
        // A string containing a MathML version of the math
        const mml = visitor.visitTree(mathNode);

        // A string containing braille version of the MathML
        const braille = toSpeech(mml);

        return braille;
    }
}

export const prefigBrowserApi = new PrefigBrowserApi();

(globalThis as any).prefigBrowserApi = prefigBrowserApi;
