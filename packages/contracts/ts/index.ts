// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { AccessDto } from "@contracts/generated/AccessDto";
import type { AccessNotice } from "@contracts/generated/AccessNotice";
import type { AnswerDto } from "@contracts/generated/AnswerDto";
import type { AssistantDto } from "@contracts/generated/AssistantDto";
import type { CertificateDto } from "@contracts/generated/CertificateDto";
import type { CloudServerDto } from "@contracts/generated/CloudServerDto";
import type { ConflictChoiceDto } from "@contracts/generated/ConflictChoiceDto";
import type { ConnectionDto } from "@contracts/generated/ConnectionDto";
import type { CountsDto } from "@contracts/generated/CountsDto";
import type { DocumentKindDto } from "@contracts/generated/DocumentKindDto";
import type { DocumentsDto } from "@contracts/generated/DocumentsDto";
import type { EditDto } from "@contracts/generated/EditDto";
import type { EditorStatusDto } from "@contracts/generated/EditorStatusDto";
import type { EncryptedContentDto } from "@contracts/generated/EncryptedContentDto";
import type { EncryptedFileDto } from "@contracts/generated/EncryptedFileDto";
import type { EncryptionDto } from "@contracts/generated/EncryptionDto";
import type { EntryDto } from "@contracts/generated/EntryDto";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { OpenEditDto } from "@contracts/generated/OpenEditDto";
import type { PlaceDto } from "@contracts/generated/PlaceDto";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { SearchHitDto } from "@contracts/generated/SearchHitDto";
import type { SearchResultsDto } from "@contracts/generated/SearchResultsDto";
import type { SignInMethodDto } from "@contracts/generated/SignInMethodDto";
import type { SignInResult } from "@contracts/generated/SignInResult";
import type { SmartFilterDto } from "@contracts/generated/SmartFilterDto";
import type { SnippetDto } from "@contracts/generated/SnippetDto";
import type { SourceCheckDto } from "@contracts/generated/SourceCheckDto";
import type { SourceDto } from "@contracts/generated/SourceDto";
import type { SourceKindDto } from "@contracts/generated/SourceKindDto";
import type { SourceStatusDto } from "@contracts/generated/SourceStatusDto";
import type { StartedSignInDto } from "@contracts/generated/StartedSignInDto";
import type { UnsavedDto } from "@contracts/generated/UnsavedDto";
import type { UnsavedReasonDto } from "@contracts/generated/UnsavedReasonDto";
import { z } from "zod";

export type { AccessDto } from "@contracts/generated/AccessDto";
export type { AccessNotice } from "@contracts/generated/AccessNotice";
export type { AnswerDto } from "@contracts/generated/AnswerDto";
export type { AssistantDto } from "@contracts/generated/AssistantDto";
export type { AssistantRequest } from "@contracts/generated/AssistantRequest";
export type { CertificateDto } from "@contracts/generated/CertificateDto";
export type { CloudServerDto } from "@contracts/generated/CloudServerDto";
export type { ConflictChoiceDto } from "@contracts/generated/ConflictChoiceDto";
export type { ConnectionDto } from "@contracts/generated/ConnectionDto";
export type { ConnectRequest } from "@contracts/generated/ConnectRequest";
export type { CountsDto } from "@contracts/generated/CountsDto";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { DocumentKindDto } from "@contracts/generated/DocumentKindDto";
export type { DocumentsDto } from "@contracts/generated/DocumentsDto";
export type { EditDto } from "@contracts/generated/EditDto";
export type { EditorStatusDto } from "@contracts/generated/EditorStatusDto";
export type { EncryptedContentDto } from "@contracts/generated/EncryptedContentDto";
export type { EncryptedFileDto } from "@contracts/generated/EncryptedFileDto";
export type { EncryptionDto } from "@contracts/generated/EncryptionDto";
export type { EntryDto } from "@contracts/generated/EntryDto";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { FinishSignInRequest } from "@contracts/generated/FinishSignInRequest";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { OpenEditDto } from "@contracts/generated/OpenEditDto";
export type { OpenEditRequest } from "@contracts/generated/OpenEditRequest";
export type { PlaceDto } from "@contracts/generated/PlaceDto";
export type { PollSignInRequest } from "@contracts/generated/PollSignInRequest";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { ResolveEditRequest } from "@contracts/generated/ResolveEditRequest";
export type { ResolveLinkRequest } from "@contracts/generated/ResolveLinkRequest";
export type { SaveEncryptedFileRequest } from "@contracts/generated/SaveEncryptedFileRequest";
export type { SearchHitDto } from "@contracts/generated/SearchHitDto";
export type { SearchResultsDto } from "@contracts/generated/SearchResultsDto";
export type { SignInMethodDto } from "@contracts/generated/SignInMethodDto";
export type { SignInResult } from "@contracts/generated/SignInResult";
export type { SmartFilterDto } from "@contracts/generated/SmartFilterDto";
export type { SnippetDto } from "@contracts/generated/SnippetDto";
export type { SourceCheckDto } from "@contracts/generated/SourceCheckDto";
export type { SourceDto } from "@contracts/generated/SourceDto";
export type { SourceKindDto } from "@contracts/generated/SourceKindDto";
export type { SourceStatusDto } from "@contracts/generated/SourceStatusDto";
export type { StartedSignInDto } from "@contracts/generated/StartedSignInDto";
export type { StartSignInRequest } from "@contracts/generated/StartSignInRequest";
export type { UnsavedDto } from "@contracts/generated/UnsavedDto";
export type { UnsavedReasonDto } from "@contracts/generated/UnsavedReasonDto";

export const REQUEST_ID_HEADER = "X-Request-Id";

export const healthResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<HealthResponse>;

export const readyResponseSchema = z.object({
  status: z.string(),
  database: z.string(),
}) satisfies z.ZodType<ReadyResponse>;

export const errorResponseSchema = z.object({
  error: z.string(),
  code: z.string().optional(),
  field: z.string().optional(),
  details: z.record(z.string(), z.json()).optional(),
  requestId: z.string().optional(),
}) satisfies z.ZodType<ErrorResponse>;

export const sourceKindSchema = z.enum([
  "my_files",
  "folder",
  "nextcloud",
  "oxicloud",
]) satisfies z.ZodType<SourceKindDto>;

export const sourceSchema = z.object({
  id: z.string(),
  name: z.string(),
  kind: sourceKindSchema,
  account: z.string().optional(),
  address: z.string().optional(),
  isWritable: z.boolean(),
}) satisfies z.ZodType<SourceDto>;

export const documentKindSchema = z.enum([
  "document",
  "spreadsheet",
  "presentation",
]) satisfies z.ZodType<DocumentKindDto>;

export const entrySchema = z.object({
  sourceId: z.string(),
  path: z.string(),
  name: z.string(),
  kind: documentKindSchema.optional(),
  isFolder: z.boolean(),
  size: z.number().int().nonnegative(),
  modifiedAt: z.string().optional(),
  openedAt: z.string().optional(),
  isReachable: z.boolean(),
  canWrite: z.boolean(),
}) satisfies z.ZodType<EntryDto>;

export const sourceStatusSchema = z.object({
  source: sourceSchema,
  error: z.string().optional(),
  code: z.string().optional(),
}) satisfies z.ZodType<SourceStatusDto>;

export const documentsSchema = z.object({
  documents: z.array(entrySchema),
  sources: z.array(sourceStatusSchema),
}) satisfies z.ZodType<DocumentsDto>;

export const countsSchema = z.object({
  documents: z.number().int().nonnegative(),
  spreadsheets: z.number().int().nonnegative(),
  presentations: z.number().int().nonnegative(),
  isComplete: z.boolean(),
}) satisfies z.ZodType<CountsDto>;

export const sourceCheckSchema = z.object({
  sourceId: z.string(),
  counts: countsSchema.optional(),
  checkedAt: z.string(),
  failingSince: z.string().optional(),
  error: z.string().optional(),
  code: z.string().optional(),
}) satisfies z.ZodType<SourceCheckDto>;

export const snippetSchema = z.object({
  before: z.string(),
  matched: z.string(),
  after: z.string(),
}) satisfies z.ZodType<SnippetDto>;

export const searchHitSchema = z.object({
  entry: entrySchema,
  snippet: snippetSchema.optional(),
}) satisfies z.ZodType<SearchHitDto>;

export const searchResultsSchema = z.object({
  hits: z.array(searchHitSchema),
  sources: z.array(sourceStatusSchema),
  isComplete: z.boolean(),
}) satisfies z.ZodType<SearchResultsDto>;

export const assistantSchema = z.object({
  isAvailable: z.boolean(),
  model: z.string().optional(),
}) satisfies z.ZodType<AssistantDto>;

export const smartFilterSchema = z.object({
  words: z.string(),
  kind: documentKindSchema.optional(),
  sourceId: z.string().optional(),
  changedFrom: z.string().optional(),
  changedTo: z.string().optional(),
}) satisfies z.ZodType<SmartFilterDto>;

export const answerSchema = z.object({
  text: z.string(),
  documents: z.array(entrySchema),
  sources: z.array(sourceStatusSchema),
}) satisfies z.ZodType<AnswerDto>;

export const editorStatusSchema = z.object({
  isSetUp: z.boolean(),
  isConnected: z.boolean(),
  address: z.string().optional(),
  editable: z.array(z.string()),
  viewable: z.array(z.string()),
}) satisfies z.ZodType<EditorStatusDto>;

export const certificateSchema = z.object({
  serverName: z.string(),
  serverUrl: z.string(),
  subject: z.string(),
  issuer: z.string(),
  fingerprint: z.string(),
  expiresAt: z.string(),
}) satisfies z.ZodType<CertificateDto>;

export const signInMethodSchema = z.enum(["browser", "oauth"]) satisfies z.ZodType<SignInMethodDto>;

export const cloudServerSchema = z.object({
  id: z.string(),
  name: z.string(),
  kind: sourceKindSchema,
  url: z.string(),
  signInMethods: z.array(signInMethodSchema),
}) satisfies z.ZodType<CloudServerDto>;

export const connectionSchema = z.object({
  id: z.string(),
  serverId: z.string(),
  accountName: z.string(),
  createdAt: z.string(),
}) satisfies z.ZodType<ConnectionDto>;

export const startedSignInSchema = z.object({
  url: z.string(),
  userCode: z.string().optional(),
  ticket: z.string().optional(),
  intervalSeconds: z.number().optional(),
}) satisfies z.ZodType<StartedSignInDto>;

export const signInResultSchema = z.object({
  connection: connectionSchema.optional(),
}) satisfies z.ZodType<SignInResult>;

export const placeSchema = z.object({
  sourceId: z.string(),
  path: z.string(),
}) satisfies z.ZodType<PlaceDto>;

export const unsavedReasonSchema = z.enum([
  "unavailable",
  "changed",
  "missing",
  "locked",
  "refused",
]) satisfies z.ZodType<UnsavedReasonDto>;

export const unsavedSchema = z.object({
  reason: unsavedReasonSchema,
  since: z.string(),
}) satisfies z.ZodType<UnsavedDto>;

export const editSchema = z.object({
  id: z.string(),
  place: placeSchema,
  isOpen: z.boolean(),
  savedAt: z.string().optional(),
  unsaved: unsavedSchema.optional(),
  savedAs: placeSchema.optional(),
}) satisfies z.ZodType<EditDto>;

export const accessSchema = z.enum(["edit", "view"]) satisfies z.ZodType<AccessDto>;

export const accessNoticeSchema = z.enum([
  "no_permission",
  "locked",
  "format",
  "not_protected",
]) satisfies z.ZodType<AccessNotice>;

export const openEditSchema = z.object({
  edit: editSchema,
  editorUrl: z.string(),
  accessToken: z.string(),
  accessTokenTtl: z.number(),
  access: accessSchema,
  notice: accessNoticeSchema.optional(),
  lockedBy: z.string().optional(),
}) satisfies z.ZodType<OpenEditDto>;

export const conflictChoiceSchema = z.enum([
  "overwrite",
  "copy",
  "discard",
]) satisfies z.ZodType<ConflictChoiceDto>;

export const encryptionSchema = z.object({
  isAvailable: z.boolean(),
  editorUrl: z.string().optional(),
}) satisfies z.ZodType<EncryptionDto>;

export const encryptedFileSchema = z.object({
  id: z.string(),
  revision: z.number().int(),
  kid: z.string(),
  sealed: z.string(),
}) satisfies z.ZodType<EncryptedFileDto>;

export const encryptedContentSchema = z.object({
  contentId: z.string(),
}) satisfies z.ZodType<EncryptedContentDto>;

/** `{ items, total }` list envelope around `item`. */
export function listResponseSchema<T extends z.ZodType>(item: T) {
  return z.object({
    items: z.array(item),
    total: z.number().int().nonnegative(),
  });
}

/** `{ data }` details envelope around `data`. Pass `schema.nullable()` when absence is valid. */
export function detailsResponseSchema<T extends z.ZodType>(data: T) {
  return z.object({ data });
}
