import { Component, type ErrorInfo, type ReactNode } from "react";
import i18n from "@/i18n";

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
                    <main className="layout-error-screen">
                         <h1 className="text-lg font-semibold">
                              {i18n.t("common.somethingWentWrong")}
                         </h1>
                         <button
                              className="layout-error-action"
                              onClick={() => window.location.reload()}
                              type="button"
                         >
                              {i18n.t("common.tryAgain")}
                         </button>
                    </main>
               );
          }

          return this.props.children;
     }
}
