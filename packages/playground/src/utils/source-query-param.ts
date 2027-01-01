/**
 * Encodes a source string for use in the `s` query parameter, e.g.
 * `?s=<encoded>`, or a publication file for `p`. Produces unpadded, URL-safe base64 so the result never
 * needs percent-encoding.
 */
export function encodeSourceForQueryParam(source: string): string {
    const bytes = new TextEncoder().encode(source);
    let binary = "";
    for (const byte of bytes) {
        binary += String.fromCharCode(byte);
    }
    return btoa(binary)
        .replace(/\+/g, "-")
        .replace(/\//g, "_")
        .replace(/=+$/, "");
}

/**
 * The diagram in a shared link, e.g. `?s=<base64>`, used to pre-populate the
 * editor.
 */
export function getSourceFromQueryParam(): string | undefined {
    return decodeQueryParam("s");
}

/** The publication file in a shared link, `p`, which goes with its diagram. */
export function getPublicationFromQueryParam(): string | undefined {
    return decodeQueryParam("p");
}

/**
 * Reads a query parameter, if present, and decodes it as a base64 (standard or
 * URL-safe) encoded UTF-8 string.
 */
function decodeQueryParam(name: string): string | undefined {
    const raw = new URLSearchParams(window.location.search).get(name);
    if (!raw) {
        return undefined;
    }
    try {
        // Undo the `+` -> ` ` substitution `URLSearchParams` applies, and
        // accept the URL-safe base64 alphabet (`-`/`_` instead of `+`/`/`).
        const base64 = raw
            .replace(/ /g, "+")
            .replace(/-/g, "+")
            .replace(/_/g, "/");
        const padded = base64.padEnd(
            base64.length + ((4 - (base64.length % 4)) % 4),
            "=",
        );
        const binary = atob(padded);
        const bytes = Uint8Array.from(binary, (c) => c.charCodeAt(0));
        return new TextDecoder().decode(bytes);
    } catch {
        console.warn(`Ignoring malformed \`${name}\` query parameter`);
        return undefined;
    }
}
