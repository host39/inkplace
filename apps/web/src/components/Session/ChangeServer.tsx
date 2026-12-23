import Button from "@web/components/Button/Button";
import { changeServer, isApp } from "@web/device/app";
import type { FC } from "react";

/** The way back to the address of the server, which only the apps have. */
export const ChangeServer: FC = () =>
  isApp && (
    <Button variant="secondary" onClick={changeServer}>
      Change Server
    </Button>
  );
