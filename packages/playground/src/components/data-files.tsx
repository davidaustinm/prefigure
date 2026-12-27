import { ChangeEvent, useRef, useState } from "react";
import { Button, ListGroup, Modal } from "react-bootstrap";
import { FileEarmarkSpreadsheet, Trash, Upload } from "react-bootstrap-icons";
import { useStoreActions, useStoreState } from "../state";
import HiddenFileInput from "./file-input";

/** A file's size as a person would say it: "812 bytes", "1.4 MB". */
function formatSize(bytes: number): string {
    if (bytes < 1000) {
        return `${bytes} bytes`;
    }
    return bytes < 1e6
        ? `${(bytes / 1e3).toFixed(1)} kB`
        : `${(bytes / 1e6).toFixed(1)} MB`;
}

/**
 * A toolbar button that opens the list of files the diagram can read, where
 * files are added and removed.
 */
export function DataFilesButton() {
    const dataFiles = useStoreState((state) => state.dataFiles);
    const addDataFiles = useStoreActions((actions) => actions.addDataFiles);
    const removeDataFile = useStoreActions((actions) => actions.removeDataFile);
    const [show, setShow] = useState(false);
    const fileInputRef = useRef<HTMLInputElement>(null);

    async function handleFileChange(
        event: ChangeEvent<HTMLInputElement>,
    ): Promise<void> {
        const input = event.target;
        const chosen = Array.from(input.files ?? []);
        // Allow selecting the same file again, say after editing it.
        input.value = "";
        if (chosen.length === 0) {
            return;
        }
        addDataFiles(
            await Promise.all(
                chosen.map(async (file) => ({
                    name: file.name,
                    contents: new Uint8Array(await file.arrayBuffer()),
                })),
            ),
        );
    }

    return (
        <>
            <Button
                size="sm"
                onClick={() => setShow(true)}
                title="Files the diagram can read, such as a table of data or a picture"
            >
                <FileEarmarkSpreadsheet /> Data Files
                {dataFiles.length > 0 && ` (${dataFiles.length})`}
            </Button>
            <Modal show={show} onHide={() => setShow(false)} centered>
                <Modal.Header closeButton>
                    <Modal.Title>Data Files</Modal.Title>
                </Modal.Header>
                <Modal.Body>
                    <p>
                        Add a file, then use its name in the diagram:{" "}
                        <code>{`<read filename="data.csv" name="data"/>`}</code>{" "}
                        for a table, or{" "}
                        <code>{`<image source="photo.png">`}</code> for a
                        picture.
                    </p>
                    {dataFiles.length > 0 && (
                        <ListGroup className="mb-3">
                            {dataFiles.map(({ name, contents }) => (
                                <ListGroup.Item
                                    key={name}
                                    className="data-file"
                                >
                                    <code className="data-file-name">
                                        {name}
                                    </code>
                                    <span className="text-body-secondary">
                                        {formatSize(contents.length)}
                                    </span>
                                    <Button
                                        size="sm"
                                        variant="outline-danger"
                                        onClick={() => removeDataFile(name)}
                                        title={`Remove ${name}`}
                                        aria-label={`Remove ${name}`}
                                    >
                                        <Trash />
                                    </Button>
                                </ListGroup.Item>
                            ))}
                        </ListGroup>
                    )}
                    <HiddenFileInput
                        ref={fileInputRef}
                        multiple
                        onChange={handleFileChange}
                    />
                    <Button onClick={() => fileInputRef.current?.click()}>
                        <Upload /> Add Files
                    </Button>
                    <p className="text-body-secondary small mt-3 mb-0">
                        Files stay in your browser, and are gone when you close
                        or reload this page.
                    </p>
                </Modal.Body>
            </Modal>
        </>
    );
}
