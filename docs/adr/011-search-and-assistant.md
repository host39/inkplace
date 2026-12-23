# ADR-011: Search in Documents and the Assistant

## Status

Accepted

## Context

The approved design ([#32](https://github.com/host39/inkspace/issues/32)) searches the text of documents, turns a sentence into a filter and answers questions about files. Documents live on several servers, Inkspace keeps no copy of them, and many people run it on a small machine. What a language model gets to read leaves Inkspace.

## Decision

### Search

**Inkspace reads documents while it searches, and keeps no index.** An index would be a second copy of everyone's documents, and it would have to follow permissions and changes on every server.

- Names are searched in every source. Text is read from the documents a person opened last and the newest ones, up to 200, each up to 10 MB.
- A search takes at most about eight seconds. What was read by then is searched, on a thread of its own, so that other requests go on. A query has at most 500 bytes.
- The text of up to 64 MB of documents stays in memory, by the revision of the file. A restart forgets it.
- `packages/text` reads `.docx`, `.xlsx`, `.pptx`, their OpenDocument counterparts and `.csv`, with limits on what an archive may unpack to. Other formats are found by name.
- The browser searches the names of [encrypted documents](./009-end-to-end-encryption.md). Their text is not searched.

### Assistant

**The assistant is off until the operator names a model.** `AI_URL` can be any server with the chat completions API, such as Ollama or llama.cpp at home, or a hosted one. The web app hides everything about the assistant without it.

| Action | What the model gets |
| --- | --- |
| Filter With AI | The sentence, the date and the names of the person's sources |
| Ask AI | The question, and up to ten excerpts of 1,200 characters with the paths of their files, found by a search with the rights of the person |

- The model answers with text only. It has no tools, so an instruction hidden in a document can change an answer but cannot open, change or send anything.
- Encrypted documents never reach it, because the server cannot read them.
- A filter from the model is checked like one from a person, and shows as a chip that people can remove.
- An answer names the files of the excerpts it used. Questions and answers are not stored.
- Each person gets one answer at a time.

## Consequences

### Positive

- No copy of the documents, and nothing to rebuild or to back up.
- Rights are always those of the moment, because every search asks the sources.

### Negative

- Text in documents beyond the 200 is not found. The search says how many sources it covered, but not how many documents it read.
- The first search after a start is slower than the next ones.
- A hosted model reads excerpts of people's documents. The operator decides that for everyone.

### Neutral

- Answers can be wrong. The files they name are there to check them.
