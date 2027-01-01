import { PyodideInterface, loadPyodide } from "pyodide";
import { prefigBrowserApi } from "./compat-api";
import type { CompileResult, DataFile } from "./data-files";

type Options = Parameters<typeof loadPyodide>[0];

/**
 * Where a diagram's data files go in Pyodide's file system. Python runs from
 * here, since PreFigure looks for a file relative to the working directory. It
 * holds nothing else, so a data file can't replace something Python needs.
 */
const DATA_DIR = "/home/pyodide/data-files";

/**
 * Remove everything inside `dir`, including folders. A link is removed, not
 * followed.
 */
function clearDir(FS: PyodideInterface["FS"], dir: string) {
    for (const name of FS.readdir(dir) as string[]) {
        if (name === "." || name === "..") {
            continue;
        }
        const path = `${dir}/${name}`;
        if (FS.isDir(FS.lstat(path).mode)) {
            clearDir(FS, path);
            FS.rmdir(path);
        } else {
            FS.unlink(path);
        }
    }
}

/**
 * Sends what PreFigure logs to `prefigBrowserApi.log`, as the wasm builds do.
 * `prefig` is imported first because importing it removes the log's handlers.
 */
const FORWARD_LOG = `
import logging
import prefig
import prefigBrowserApi

class BrowserHandler(logging.Handler):
    def emit(self, record):
        level = "error" if record.levelno >= logging.ERROR else "warning"
        prefigBrowserApi.log(level, record.getMessage())

logging.getLogger("prefigure").addHandler(BrowserHandler(logging.WARNING))
`;

/**
 * A class for compiling a PreFigure document file using a WASM implementation of python.
 */
export class PreFigureCompiler {
    pyodide: PyodideInterface | null = null;
    _pyodide: ReturnType<typeof loadPyodide> | null = null;
    pyodideInitPromise: Promise<void> | null = null;

    /**
     * @param pyodidePromise Optionally pass in an instance of `loadPyodide` to use a custom configuration.
     */
    constructor(pyodidePromise?: ReturnType<typeof loadPyodide>) {
        if (pyodidePromise) {
            this._pyodide = pyodidePromise;
        }
    }

    /**
     * Initialize the compiler. This is safe to call multiple times.
     */
    async init(options: Options = {}) {
        // Wait for any other initialization to finish
        await this.pyodideInitPromise;
        // Don't accidentally initialize a second time!
        if (this.pyodide) {
            return;
        }

        this.pyodideInitPromise = new Promise(async (resolve, reject) => {
            try {
                // Prefer `._pyodide` over creating a new pyodide instance
                // since `._pyodide` was provided by the user.
                this.pyodide =
                    (await this._pyodide) || (await loadPyodide(options));

                // There may be some MathJax etc. setup that needs to be done
                await prefigBrowserApi.initFinished;

                // Set up our global compatibility API so it can be imported from Python with `import prefigBrowserApi`
                this.pyodide.registerJsModule(
                    "prefigBrowserApi",
                    prefigBrowserApi,
                );

                // We want to make sure to load the prefig package from the same location that we are loading all
                // the other packages from. This is accessing the internal `._api` from pyodide and might break in the
                // future.
                const PREFIG_PATH =
                    ((this.pyodide as any)._api.config.indexURL as string) +
                    "prefig-0.8.3-py3-none-any.whl";
                const SEGNO_PATH =
                    ((this.pyodide as any)._api.config.indexURL as string) +
                    "segno-1.6.6-py3-none-any.whl";

                // Load all the dependencies
                await this.pyodide.loadPackage([
                    "micropip",
                    "packaging",
                    "lxml",
                    "numpy",
                    "scipy",
                    "shapely",
                    "click",
                    "networkx",
                    PREFIG_PATH,
                    SEGNO_PATH,
                ]);

                this.pyodide.FS.mkdirTree(DATA_DIR);
                this.pyodide.FS.chdir(DATA_DIR);
                this.pyodide.runPython(FORWARD_LOG);
            } catch (e) {
                reject(e);
            }

            resolve();
        });

        await this.pyodideInitPromise;
    }

    _checkInit(): asserts this is { pyodide: PyodideInterface } {
        if (!this.pyodide) {
            throw new Error("Compiler not initialized");
        }
    }

    /**
     * Make `dataFiles` the only files in `DATA_DIR`.
     */
    _writeDataFiles(dataFiles: readonly DataFile[]) {
        this._checkInit();
        const { FS } = this.pyodide;
        clearDir(FS, DATA_DIR);
        for (const { name, contents } of dataFiles) {
            FS.writeFile(`${DATA_DIR}/${name}`, contents);
        }
    }

    /**
     * Compile the given PreFigure source, returning the SVG, any annotations, and
     * what PreFigure logged. The diagram can use `dataFiles`, and `publication` is
     * the text of the publication file to apply to it.
     */
    async compile(
        mode: "svg" | "tactile",
        source: string,
        dataFiles: readonly DataFile[] = [],
        publication = "",
    ): Promise<CompileResult> {
        this._checkInit();
        this._writeDataFiles(dataFiles);
        prefigBrowserApi.startBuild(dataFiles);

        const result = await this.pyodide.runPython(`
import prefig
prefig.engine.build_from_string(
    "${mode}",
    ${JSON.stringify(source)},
    publication_string=${JSON.stringify(publication)},
)
        `);
        const [svg, annotations] = result;
        return { svg, annotations, messages: prefigBrowserApi.messages };
    }
}
