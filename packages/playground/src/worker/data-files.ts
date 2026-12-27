/**
 * A file a diagram can use: a table for `<read filename="..."/>` or a picture
 * for `<image source="..."/>`. The diagram finds it by `name`.
 */
export interface DataFile {
    name: string;
    contents: Uint8Array;
}

/** Something PreFigure reported while it built a diagram, such as a file it couldn't find. */
export interface BuildMessage {
    level: "error" | "warning";
    text: string;
}

/** What each compiler returns. */
export interface CompileResult {
    svg: string;
    annotations: string;
    messages: BuildMessage[];
}
