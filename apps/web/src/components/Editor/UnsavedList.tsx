import { fetchUnsaved } from "@web/api/routes/edits";
import { UnsavedNotice } from "@web/components/Editor/UnsavedNotice";
import { PlaceLabel } from "@web/components/Files/PlaceLabel";
import { Notice } from "@web/components/Notice/Notice";
import { useRemote } from "@web/hooks/useRemote";
import { useLibrary } from "@web/library/context";
import { editorPath } from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

/**
 * Documents whose changes did not reach their file. Editors hand most changes over when they
 * close, so this is where people often learn about a conflict.
 */
export const UnsavedList: FC = () => {
  const { revision, refresh } = useLibrary();
  const { data } = useRemote("unsaved", fetchUnsaved, revision);
  if (!data?.length) {
    return null;
  }
  return (
    <section aria-label="Unsaved Changes" className="flex flex-col gap-2">
      {data.map((edit) =>
        edit.unsaved ? (
          <UnsavedNotice key={edit.id} edit={edit} unsaved={edit.unsaved} onResolved={refresh}>
            <PlaceLabel {...edit.place} />
          </UnsavedNotice>
        ) : (
          edit.savedAs && (
            <Notice
              key={edit.id}
              tone="info"
              actions={
                <Link to={editorPath(edit.savedAs)} className="font-semibold underline">
                  Open Copy
                </Link>
              }
            >
              <strong className="font-semibold">Your changes are in a copy.</strong>
              <PlaceLabel {...edit.savedAs} />
            </Notice>
          )
        )
      )}
    </section>
  );
};
