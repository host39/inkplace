import {
  type AnswerDto,
  type AssistantDto,
  answerSchema,
  assistantSchema,
  detailsResponseSchema,
  type SmartFilterDto,
  smartFilterSchema,
} from "@inkspace/contracts";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const assistantResponse = detailsResponseSchema(assistantSchema);
const filterResponse = detailsResponseSchema(smartFilterSchema);
const answerResponse = detailsResponseSchema(answerSchema);

export async function fetchAssistant(signal?: AbortSignal): Promise<AssistantDto> {
  return (await apiFetch(API.assistant, assistantResponse, { signal })).data;
}

/** Turns "budgets from last year" into a filter. */
export async function describeFilter(text: string): Promise<SmartFilterDto> {
  const options = { method: "POST", body: { text } } as const;
  return (await apiFetch(API.assistantFilter, filterResponse, options)).data;
}

/** Answers a question from what the files of the person say. */
export async function askAssistant(text: string): Promise<AnswerDto> {
  const options = { method: "POST", body: { text } } as const;
  return (await apiFetch(API.assistantAnswers, answerResponse, options)).data;
}
