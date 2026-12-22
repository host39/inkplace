import { describeError } from "@web/api/client";
import { finishSignIn } from "@web/api/routes/connections";
import { ErrorView } from "@web/components/Error/ErrorView";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useLibrary } from "@web/library/context";
import path from "@web/routes/path";
import { type FC, useEffect, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

/** Where an OAuth2 server sends people after they agreed, or did not. */
const CallbackPage: FC = () => {
  const [params] = useSearchParams();
  const { refresh } = useLibrary();
  const navigate = useNavigate();
  const [error, setError] = useState<string>();
  const hasStarted = useRef(false);
  const state = params.get("state");
  const code = params.get("code");

  useEffect(() => {
    // The code works once.
    if (!state || !code || hasStarted.current) {
      return;
    }
    hasStarted.current = true;
    finishSignIn({ state, code }).then(
      () => {
        refresh();
        navigate(path.sources, { replace: true });
      },
      (reason: unknown) => setError(describeError(reason))
    );
  }, [state, code, refresh, navigate]);

  const problem = error ?? (state && code ? undefined : "The server did not grant access.");
  return (
    <>
      <PageTitle page="Connect Account" />
      {problem ? (
        <ErrorView
          title="Account Not Connected"
          onRetry={() => navigate(path.sources, { replace: true })}
        >
          {problem}
        </ErrorView>
      ) : (
        <DefaultLoading label="Connecting" />
      )}
    </>
  );
};

export default CallbackPage;
