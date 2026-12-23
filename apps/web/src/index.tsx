import { ErrorBoundary } from "@web/components/Error/ErrorBoundary";
import { SessionGate } from "@web/components/Session/SessionGate";
import { UpdateNotice } from "@web/components/UpdateNotice/UpdateNotice";
import { applyAppearance } from "@web/preferences";
import { startPwa } from "@web/pwa/release";
import { AppRouter } from "@web/routes";
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";

applyAppearance();

const container = document.getElementById("root");
if (container) {
  ReactDOM.createRoot(container).render(
    <React.StrictMode>
      <BrowserRouter>
        <ErrorBoundary>
          <SessionGate>
            <AppRouter />
          </SessionGate>
        </ErrorBoundary>
        <UpdateNotice />
      </BrowserRouter>
    </React.StrictMode>
  );
}

startPwa();
