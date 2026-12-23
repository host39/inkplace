import "@web/assets/styles/main.css";
import { AppShell } from "@web/components/Shell/AppShell";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { LibraryProvider } from "@web/library/LibraryProvider";
import CallbackPage from "@web/routes/callback/page";
import FolderPage from "@web/routes/folder/page";
import LibraryPage from "@web/routes/library/page";
import NotFoundPage from "@web/routes/not-found/page";
import path from "@web/routes/path";
import SearchPage from "@web/routes/search/page";
import SourcesPage from "@web/routes/sources/page";
import { lazy, Suspense } from "react";
import { Route, Routes } from "react-router-dom";

const EditorPage = lazy(() => import("@web/routes/editor/page"));
const GeneralPage = lazy(() => import("@web/routes/settings/general"));
const DocumentEditorPage = lazy(() => import("@web/routes/settings/editor"));
const CertificatesPage = lazy(() => import("@web/routes/settings/certificates"));
const AccountPage = lazy(() => import("@web/routes/settings/account"));
const EncryptionPage = lazy(() => import("@web/routes/settings/encryption"));
const PeoplePage = lazy(() => import("@web/routes/settings/people"));

export function AppRouter() {
  return (
    <LibraryProvider>
      <Suspense fallback={<DefaultLoading />}>
        <Routes>
          <Route path={path.editor} element={<EditorPage />} />
          <Route element={<AppShell />}>
            <Route path={path.home} element={<LibraryPage key="home" />} />
            <Route path={path.documents} element={<LibraryPage key="document" kind="document" />} />
            <Route
              path={path.spreadsheets}
              element={<LibraryPage key="spreadsheet" kind="spreadsheet" />}
            />
            <Route
              path={path.presentations}
              element={<LibraryPage key="presentation" kind="presentation" />}
            />
            <Route path={path.search} element={<SearchPage />} />
            <Route path={path.sources} element={<SourcesPage />} />
            <Route path={path.source} element={<FolderPage />} />
            <Route path={path.connected} element={<CallbackPage />} />
            <Route path={path.settings} element={<GeneralPage />} />
            <Route path={path.documentEditor} element={<DocumentEditorPage />} />
            <Route path={path.certificates} element={<CertificatesPage />} />
            <Route path={path.account} element={<AccountPage />} />
            <Route path={path.encryption} element={<EncryptionPage />} />
            <Route path={path.people} element={<PeoplePage />} />
            <Route path={path.notFound} element={<NotFoundPage />} />
          </Route>
        </Routes>
      </Suspense>
    </LibraryProvider>
  );
}
