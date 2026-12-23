import "@page/main.css";
import { ConnectScreen } from "@page/ConnectScreen";
import { applyAppearance } from "@web/preferences";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

applyAppearance();

const container = document.getElementById("root");
if (container) {
  createRoot(container).render(
    <StrictMode>
      <ConnectScreen />
    </StrictMode>
  );
}
