import { useState } from "react";
import { Nav, Tab } from "react-bootstrap";
import { useStoreState } from "../state";
import { DEFAULT_PUBLICATION } from "../utils/default-publication";
import { SourceEditor } from "./editor";
import { PublicationEditor } from "./publication";

/**
 * What the diagram is made from, a tab each: its source and the publication file.
 */
export function EditorPanel() {
    const [tab, setTab] = useState("source");
    const [publicationOpened, setPublicationOpened] = useState(false);
    // Say so when there are settings that the source doesn't show. They may have
    // come with a shared link.
    const publicationEdited = useStoreState(
        (state) => state.publication !== DEFAULT_PUBLICATION,
    );

    function selectTab(key: string | null) {
        setTab(key ?? "source");
        if (key === "publication") {
            setPublicationOpened(true);
        }
    }

    // The editors are outside `Tab.Container`, which would make tabs of the
    // buttons in their toolbars. Both stay mounted, so that each keeps its
    // cursor and its undo history, but the second only once it is wanted.
    return (
        <>
            <Tab.Container id="editor" activeKey={tab} onSelect={selectTab}>
                <Nav variant="tabs" className="editor-tabs">
                    <Nav.Link as="button" eventKey="source">
                        Source Code
                    </Nav.Link>
                    <Nav.Link
                        as="button"
                        eventKey="publication"
                        title="Settings for every diagram of a project, such as default styles and TeX macros"
                    >
                        Publication File{publicationEdited && " (edited)"}
                    </Nav.Link>
                </Nav>
            </Tab.Container>
            <div
                className="editor-container"
                role="tabpanel"
                id="editor-tabpane-source"
                aria-labelledby="editor-tab-source"
                hidden={tab !== "source"}
            >
                <SourceEditor />
            </div>
            <div
                className="editor-container"
                role="tabpanel"
                id="editor-tabpane-publication"
                aria-labelledby="editor-tab-publication"
                hidden={tab !== "publication"}
            >
                {publicationOpened && <PublicationEditor />}
            </div>
        </>
    );
}
