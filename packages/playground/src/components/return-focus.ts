import type { Monaco } from "@monaco-editor/react";
import type { RefObject } from "react";
import type { editor as MonacoEditor } from "monaco-editor";

/**
 * Make Escape move the focus from the editor to its toolbar. Tab types a tab in
 * the editor, so without this there is no way out of it from the keyboard.
 */
export function returnFocusOnEscape(
    editor: MonacoEditor.IStandaloneCodeEditor,
    monaco: Monaco,
    toolbarRef: RefObject<HTMLElement>,
) {
    editor.addAction({
        id: "return-focus",
        label: "Return focus",
        keybindings: [monaco.KeyCode.Escape],
        run: () => {
            const activeElement =
                document.activeElement instanceof HTMLElement
                    ? document.activeElement
                    : editor.getDomNode();
            activeElement?.blur();
            if (toolbarRef.current) {
                toolbarRef.current.focus();
            }
        },
    });
}
