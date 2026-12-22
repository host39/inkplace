import type { DocumentsDto } from "@inkspace/contracts";
import { MAX_DOCUMENTS } from "@web/api/routes/documents";
import type { FC } from "react";

type SearchSummaryProps = {
  result: DocumentsDto;
  limit?: number;
};

export function summarize({ documents, sources }: DocumentsDto, limit = MAX_DOCUMENTS): string {
  const count = documents.length >= limit ? `${limit}+` : String(documents.length);
  const found = `${count} ${documents.length === 1 ? "File" : "Files"}`;
  const missing = sources.filter((status) => status.error).map((status) => status.source.name);
  return missing.length > 0 ? `${found} · Not Searched: ${missing.join(", ")}` : found;
}

export const SearchSummary: FC<SearchSummaryProps> = ({ result, limit }) => (
  <p role="status" className="text-xs text-muted">
    {summarize(result, limit)}
  </p>
);
