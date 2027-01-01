import { useEffect, useState } from "react";
import { Alert, Button } from "react-bootstrap";
import { useStoreActions, useStoreState } from "../state";
import { summarizeError } from "../lsp-client/compile-error";

/**
 * Why the diagram couldn't be built, if it couldn't. The mistake may be in the
 * source or in the publication file, so it is shown beside both.
 */
export function CompileError() {
    const error = useStoreState((state) => state.errorState);
    const setErrorState = useStoreActions((actions) => actions.setErrorState);
    const [showDetails, setShowDetails] = useState(false);

    // Collapse the details section whenever the error changes (including
    // when it's cleared), so a new failure doesn't inherit the old expanded
    // state and a dismissed error doesn't leave stale details lying around.
    useEffect(() => {
        setShowDetails(false);
    }, [error]);

    if (!error) {
        return null;
    }
    return (
        <Alert
            variant="danger"
            onClose={() => setErrorState("")}
            dismissible
            className="compile-error-alert"
        >
            <div className="compile-error-summary">
                <strong>Compile error:</strong> {summarizeError(error)}
            </div>
            {summarizeError(error) !== error.trim() && (
                <Button
                    size="sm"
                    variant="link"
                    className="compile-error-toggle"
                    onClick={() => setShowDetails((shown) => !shown)}
                >
                    {showDetails ? "Hide details" : "Show details"}
                </Button>
            )}
            {showDetails && (
                <pre className="compile-error-details">{error}</pre>
            )}
        </Alert>
    );
}
