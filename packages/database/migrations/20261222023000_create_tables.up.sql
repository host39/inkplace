-- Accounts on other servers that people connected.
CREATE TABLE connections (
  created_at   timestamptz NOT NULL,
  id           uuid        PRIMARY KEY,
  user_id      uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  -- The id of the server in the sources file.
  server_id    text        NOT NULL,
  account_id   text        NOT NULL,
  account_name text        NOT NULL,
  -- Sealed for this row and this person.
  credential   bytea       NOT NULL,
  CONSTRAINT connections_account_key UNIQUE (user_id, server_id, account_id)
);

-- What people opened last. Files that are encrypted end to end never get here.
CREATE TABLE opened_documents (
  opened_at timestamptz NOT NULL,
  user_id   uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  source    text        NOT NULL,
  path      text        NOT NULL
);

-- The hash keeps long paths within the size of an index entry.
CREATE UNIQUE INDEX opened_documents_key ON opened_documents (user_id, source, md5(path));

CREATE INDEX opened_documents_opened_at_idx ON opened_documents (user_id, opened_at);

-- Documents that are or were open in the editor.
CREATE TABLE edits (
  touched_at             timestamptz NOT NULL,
  closed_at              timestamptz,
  source_lock_expires_at timestamptz,
  editor_lock_expires_at timestamptz,
  unsaved_since          timestamptz,
  -- When the file last got changes from the editor.
  saved_at               timestamptz,
  version                bigint      NOT NULL,
  base_size              bigint,
  unsaved_size           bigint,
  id                     uuid        PRIMARY KEY,
  -- Whose file it is, or NULL in a folder that several people share.
  owner_id               uuid        REFERENCES auth.users (id) ON DELETE CASCADE,
  -- Who opened or saved it last.
  user_id                uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  -- The file in the spool folder with the changes that wait.
  unsaved_id             uuid,
  source                 text        NOT NULL,
  path                   text        NOT NULL,
  seen_revision          text        NOT NULL,
  base_revision          text,
  base_sha256            bytea,
  source_lock            text,
  editor_lock            text,
  unsaved_sha256         bytea,
  unsaved_reason         text,
  saved_as_source        text,
  saved_as_path          text,
  CONSTRAINT edits_base_check CHECK (num_nulls(base_revision, base_sha256, base_size) IN (0, 3)),
  CONSTRAINT edits_source_lock_check CHECK (num_nulls(source_lock, source_lock_expires_at) IN (0, 2)),
  CONSTRAINT edits_editor_lock_check CHECK (num_nulls(editor_lock, editor_lock_expires_at) IN (0, 2)),
  CONSTRAINT edits_unsaved_check CHECK (
    num_nulls(unsaved_id, unsaved_size, unsaved_sha256, unsaved_reason, unsaved_since) IN (0, 5)
  ),
  CONSTRAINT edits_unsaved_reason_check CHECK (
    unsaved_reason IN ('unavailable', 'changed', 'missing', 'locked', 'refused')
  ),
  CONSTRAINT edits_saved_as_check CHECK (num_nulls(saved_as_source, saved_as_path) IN (0, 2))
);

-- A file is open at most once. The hash keeps long paths within the size of an index entry.
CREATE UNIQUE INDEX edits_open_key ON edits (owner_id, source, md5(path)) NULLS NOT DISTINCT
WHERE closed_at IS NULL;

CREATE INDEX edits_user_id_idx ON edits (user_id, touched_at);

-- What the token of an editor window allows.
CREATE TABLE edit_grants (
  expires_at timestamptz NOT NULL,
  edit_id    uuid        NOT NULL REFERENCES edits (id) ON DELETE CASCADE,
  user_id    uuid        NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  can_write  boolean     NOT NULL,
  -- SHA-256 of the token.
  token_hash bytea       PRIMARY KEY
);

CREATE INDEX edit_grants_edit_id_idx ON edit_grants (edit_id);

-- My files of accounts that are encrypted end to end. Names, sizes and times are in the sealed record.
CREATE TABLE encrypted_files (
  revision   bigint NOT NULL,
  -- Without its vault nobody could read a file again. So a vault with files cannot be deleted.
  user_id    uuid   NOT NULL REFERENCES auth.vaults (user_id),
  -- Chosen by the browser.
  id         uuid   NOT NULL,
  -- The file in the encrypted folder.
  content_id uuid   NOT NULL,
  -- The key that sealed the record and the content.
  kid        text   NOT NULL,
  sealed     text   NOT NULL,
  CONSTRAINT encrypted_files_pkey PRIMARY KEY (user_id, id),
  CONSTRAINT encrypted_files_content_id_key UNIQUE (content_id),
  -- Deleting an account deletes its files too.
  CONSTRAINT encrypted_files_account_fkey FOREIGN KEY (user_id) REFERENCES auth.users (id) ON DELETE CASCADE
);
