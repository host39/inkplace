## The product

Inkspace is a lightweight self-hosted workspace for finding and editing documents, spreadsheets and presentations. The experience should be as convenient as starting from the Google Docs or Sheets home screen but with the owner's own storage and trusted clients. It is not a plan to write a new office editor from scratch.

## Find and open work

- Sign in once and see documents from the service itself as well as authorized external or local sources. A user can browse the combined library or narrow it to a particular source or document type. OneDrive, Nextcloud, server paths and files directly stored on the service are the candidates named in the meeting; prioritization and feasibility remain open.
- Find a known file in a clear list or grid and open it in an appropriate editor. The user does not have to remember which document server handles the edit, but should be able to tell where the source file lives. Do not silently copy to another source while appearing to edit the original.
- Edit in the browser via an appropriate existing document editor and be able to verify where the saved result went. If a source is unavailable, or the owner can view but not edit an item, show the limitation without disrupting access to other sources. Avoid promising capabilities of an editor or integration before they are verified.

### Additional project details

- Explore a Rust-based browsing/management server with one account, grid/list views, and document, spreadsheet and presentation entry points. Illustrative routes: <code>office.homelab.com</code> and <code>docs</code>, <code>sheets</code>, <code>slides</code> subdomains; these hostnames are placeholders.
- Show files uploaded to the server alongside configured server paths, OneDrive, Nextcloud and possible other sources. Integrate browser editing through a vetted document server, in the manner of Nextcloud's document-editor integration. EuroOffice was preferred for evaluation over OnlyOffice; compare reuse of suitable OnlyOffice components and [GenOffice.ai](http://GenOffice.ai) for AI integration, existing clients and reduced effort. No base selected yet.

## Trusted clients and sensible resource use

- On phone and desktop, sign in to the home-lab service, browse the same documents and open them for supported editing. A home lab using a certificate it has deliberately trusted should be supported without turning off certificate checks. The client should not require the owner to adopt an external hosted identity or storage service merely to see self-hosted files.
- Evaluate existing editor and client options for trust, runtime footprint, compatibility and ease of integration. EuroOffice, OnlyOffice components and GenOffice were candidates, not commitments. The value is a trustworthy file hub and coherent client experience; an editor switch is justified only if it improves that result.

### Additional project details

- Deliver trusted phone and desktop clients that can sign into the home-lab server, browse its sources and open/edit documents. Evaluate adapting a suitable existing mobile/desktop client rather than a rewrite. Support self-signed home-lab certs through explicit trust rather than bypassing verification. Inkspace is the chosen name; verify product boundaries, source provenance and resource use in the initial research.

## What to validate

Sign in, find documents from two distinct sources, and open and save a representative document, spreadsheet and presentation with the correct permissions. Repeat a supported workflow on a phone and confirm that a disconnected source doesn't make the rest of the workspace unusable.
