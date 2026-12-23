import type { SearchResultsDto, SourceDto, SourceStatusDto } from "@inkspace/contracts";

type NameOf = (source: SourceDto) => string;

const count = (amount: number, one: string, many = `${one}s`) =>
  `${amount} ${amount === 1 ? one : many}`;

function missing(sources: SourceStatusDto[], nameOf: NameOf): string {
  return sources
    .filter(({ error }) => error)
    .map(({ source }) => nameOf(source))
    .join(", ");
}

const answered = (sources: SourceStatusDto[]) => sources.filter(({ error }) => !error).length;

/** `5 Files Match in 3 Sources · OxiCloud Not Searched` */
export function describeResult(
  { hits, sources, isComplete }: SearchResultsDto,
  nameOf: NameOf
): string {
  const skipped = missing(sources, nameOf);
  const parts = [
    hits.length === 0
      ? `No File Matches in ${count(answered(sources), "Source")}`
      : `${count(hits.length, "File Matches", "Files Match")} in ${count(answered(sources), "Source")}`,
    skipped && `${skipped} Not Searched`,
    !isComplete && "Older Files Searched by Name Only",
  ];
  return parts.filter(Boolean).join(" · ");
}

/** `Answered From 3 Sources You Can Read · OxiCloud Skipped` */
export function describeAnswer(sources: SourceStatusDto[], nameOf: NameOf): string {
  const skipped = missing(sources, nameOf);
  const read = `Answered From ${count(answered(sources), "Source")} You Can Read`;
  return skipped ? `${read} · ${skipped} Skipped` : read;
}
