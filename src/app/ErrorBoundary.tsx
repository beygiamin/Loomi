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

     static getDerivedStateFromError(): ErrorBoundaryState {
          return { hasError: true };
     }

     componentDidCatch(error: Error, errorInfo: ErrorInfo) {
          console.error("Application rendering error:", error, errorInfo);
     }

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
