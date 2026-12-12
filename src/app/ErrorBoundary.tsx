import { Component, type ErrorInfo, type ReactNode } from "react";
import i18n from "@/i18n";
import { Button } from "@/components/ui/button/Button";
import styles from "@/styles/layout.module.css";

type ErrorBoundaryProps = {
     children: ReactNode;
};

type ErrorBoundaryState = {
     hasError: boolean;
};

export class ErrorBoundary extends Component<
     ErrorBoundaryProps,
     ErrorBoundaryState
> {
     state: ErrorBoundaryState = { hasError: false };

     /** Converts a render failure into the boundary's fallback state.
      * @returns State indicating that an error was caught.
      */
     static getDerivedStateFromError(): ErrorBoundaryState {
          return { hasError: true };
     }

     /** Logs details about a rendering error after it is caught.
      * @param error - The error thrown while rendering a descendant.
      * @param errorInfo - React's component stack information for the error.
      * @returns No value.
      */
     componentDidCatch(error: Error, errorInfo: ErrorInfo) {
          console.error("Application rendering error:", error, errorInfo);
     }

     /** Renders the children or a reload action after a descendant fails.
      * @returns The normal children or the localized error fallback.
      */
     render() {
          if (this.state.hasError) {
               return (
                    <main className={styles.errorScreen}>
                         <h1 className={styles.errorTitle}>
                              {i18n.t("common.somethingWentWrong")}
                         </h1>
                         <Button
                              className={styles.errorAction}
                              onClick={() => window.location.reload()}
                              type="button"
                              variant="outline"
                         >
                              {i18n.t("common.tryAgain")}
                         </Button>
                    </main>
               );
          }

          return this.props.children;
     }
}
