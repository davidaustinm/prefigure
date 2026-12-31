import Editor from "@monaco-editor/react";
import { ChangeEvent, useRef } from "react";
import { Button, Dropdown, Nav, SplitButton } from "react-bootstrap";
import { Download, Trash, Upload } from "react-bootstrap-icons";
import { saveAs } from "file-saver";
import { useStoreActions, useStoreState } from "../state";
import { DEFAULT_PUBLICATION } from "../utils/default-publication";
import { BuildMessages } from "./build-messages";
import { CompileError } from "./compile-error";
import HiddenFileInput from "./file-input";
import { returnFocusOnEscape } from "./return-focus";

/**
 * The name PreFigure looks for in a project's folder.
 */
const FILENAME = "pf_publication.xml";

/**
 * An editor for the publication file, which has the settings that apply to every
 * diagram of a project: how elements look unless they say otherwise, colors,
 * styles and TeX macros. Here it applies to the one diagram there is.
 */
export function PublicationEditor() {
    const publication = useStoreState((state) => state.publication);
    const setPublication = useStoreActions((actions) => actions.setPublication);
    const toolbarRef = useRef<HTMLDivElement>(null);
    const fileInputRef = useRef<HTMLInputElement>(null);

    async function handleFileChange(
        event: ChangeEvent<HTMLInputElement>,
    ): Promise<void> {
        const input = event.target;
        const file = input.files?.[0];
        if (file) {
            setPublication(await file.text());
        }
        // Allow selecting the same file again.
        input.value = "";
    }

    return (
        <div className="panel-frame">
            <div className="editor-buffer">
                <Editor
                    width="100%"
                    height="100%"
                    path={FILENAME}
                    language="xml"
                    value={publication}
                    onMount={(editor, monaco) =>
                        returnFocusOnEscape(editor, monaco, toolbarRef)
                    }
                    options={{
                        minimap: { enabled: false },
                        // What is wrong with this file is given by line.
                        lineNumbersMinChars: 3,
                    }}
                    onChange={(value) => setPublication(value ?? "")}
                />
            </div>
            <CompileError />
            <BuildMessages />
            <Nav className="panel-toolbar" ref={toolbarRef} tabIndex={0}>
                <Button
                    size="sm"
                    variant="warning"
                    onClick={() => setPublication(DEFAULT_PUBLICATION)}
                    title="Go back to a publication file with no settings"
                >
                    <Trash /> Clear
                </Button>
                <div className="toolbar-actions">
                    <HiddenFileInput
                        ref={fileInputRef}
                        accept=".xml"
                        onChange={handleFileChange}
                    />
                    <SplitButton
                        size="sm"
                        title={
                            <>
                                <Download /> Download Publication File
                            </>
                        }
                        onClick={() =>
                            saveAs(
                                new Blob([publication], {
                                    type: "text/plain;charset=utf-8",
                                }),
                                FILENAME,
                            )
                        }
                    >
                        <Dropdown.Item
                            onClick={() => fileInputRef.current?.click()}
                        >
                            <Upload /> Upload Publication File
                        </Dropdown.Item>
                    </SplitButton>
                </div>
            </Nav>
        </div>
    );
}
