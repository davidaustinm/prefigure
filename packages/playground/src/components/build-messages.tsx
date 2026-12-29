import { useEffect, useState } from "react";
import { Alert } from "react-bootstrap";
import { useStoreState } from "../state";

/**
 * What PreFigure reported about a diagram that built. When something is wrong
 * with an element, PreFigure logs it and draws what it can, so without this a
 * part of the diagram would be missing with no word of why.
 */
export function BuildMessages() {
    const messages = useStoreState((state) => state.messages);
    // One mistake can be reported for every point of a graph.
    const lines = [...new Set(messages.map((message) => message.text))];
    const summary = lines.join("\n");
    const [dismissed, setDismissed] = useState("");

    // A message that has been dismissed comes back only after it has gone away.
    useEffect(() => {
        if (summary !== dismissed) {
            setDismissed("");
        }
    }, [summary]);

    if (!summary || summary === dismissed) {
        return null;
    }
    return (
        <Alert
            variant="warning"
            onClose={() => setDismissed(summary)}
            dismissible
            className="compile-error-alert"
        >
            <div className="compile-error-summary">
                <strong>PreFigure reported:</strong>
                <ul className="build-messages">
                    {lines.map((line) => (
                        <li key={line}>{line}</li>
                    ))}
                </ul>
            </div>
        </Alert>
    );
}
