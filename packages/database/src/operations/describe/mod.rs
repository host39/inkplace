//! Registry of application tables and what the `readonly` role may read from them.
//!
//! Register each table as domains are added so readonly grants stay in sync. `migrate` revokes
//! `SELECT` on every table, then grants it back only for tables listed here.

/// A column the readonly role must not read, with the reason (for example a secret or token).
#[derive(Clone, Copy, Debug)]
pub struct OmittedColumn {
    pub name: &'static str,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TableDoc {
    pub name: &'static str,
    pub summary: &'static str,
    pub omitted_columns: &'static [OmittedColumn],
}

pub const SCHEMA_TABLES: &[TableDoc] = &[
    TableDoc {
        name: "connections",
        summary: "Accounts on Nextcloud and OxiCloud servers that people connected",
        omitted_columns: &[OmittedColumn {
            name: "credential",
            reason: "sealed app password or tokens",
        }],
    },
    TableDoc {
        name: "edits",
        summary: "Documents that are or were open in the editor",
        omitted_columns: &[
            OmittedColumn {
                name: "source_lock",
                reason: "allows writing to a locked file",
            },
            OmittedColumn {
                name: "editor_lock",
                reason: "allows saving in place of the editor",
            },
        ],
    },
    TableDoc {
        name: "edit_grants",
        summary: "Editor windows and what they may do",
        omitted_columns: &[OmittedColumn {
            name: "token_hash",
            reason: "identifies the token of a window",
        }],
    },
];
