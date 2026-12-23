# Sources

A source is a place documents live in. Everyone has **Inkspace Storage**, which Inkspace keeps in `DATA_DIR`. The operator adds folders of the server and Nextcloud or OxiCloud servers in a TOML file and names it in `SOURCES_FILE`. Inkspace reads it at startup and refuses to start when something in it is wrong.

```toml
[[folder]]
id = "team"
name = "Team"
path = "/srv/team"
access = "read_write"
audience = "everyone"

[[server]]
id = "cloud"
name = "Nextcloud"
kind = "nextcloud"
url = "https://cloud.example.com"

[[server]]
id = "drive"
name = "OxiCloud"
kind = "oxicloud"
url = "http://oxicloud:8086"
public_url = "https://drive.example.com"
```

## Folders

| Setting | Required | Default | Description |
| --- | --- | --- | --- |
| `id` | Yes | none | Lowercase letters, digits and `-`. Keep it, because open documents refer to it |
| `name` | Yes | none | What people see |
| `path` | Yes | none | Absolute path. Links in it that lead outside are not followed |
| `access` | No | `read_only` | `read_only` or `read_write` |
| `audience` | No | `administrators` | `administrators` or `everyone` who can sign in |

Inkspace writes with its own user (`10001` in the container), which therefore needs access to the folder.

## Servers

Each person connects their own account and sees what that account sees.

| Setting | Required | Default | Description |
| --- | --- | --- | --- |
| `id` | Yes | none | As for folders. Accounts stay connected only while it stays the same |
| `name` | Yes | none | What people see |
| `kind` | Yes | none | `nextcloud` or `oxicloud` |
| `url` | Yes | none | Where Inkspace reaches the server, with its path if it has one |
| `public_url` | No | `url` | Where people reach it in the browser. Links people paste start with this |
| `ca_certificate` | No | none | PEM file with the certificate of the server or of the authority that signed it, trusted for this server in addition to the authorities of the system |
| `oauth` | No | none | Nextcloud only, see below |

Verification of certificates cannot be turned off. Administrators see the listed certificates under **Settings, Trusted Certificates**. Use `https` unless the server is on the same machine or private network.

### Nextcloud

People sign in on their Nextcloud page, which creates an app password for Inkspace, or paste an app password. Nothing has to be set up for that. Install the **Temporary files lock** app (`files_lock`): without it Nextcloud has no locks that keep others out, and Inkspace warns about that.

To offer OAuth2 as well, an administrator of Nextcloud adds a client under **Administration settings, Security** with the redirect address `<APP_URL>/connections/callback`. Put the secret in a file:

```toml
oauth = { client_id = "...", client_secret_file = "/run/secrets/nextcloud" }
```

App passwords and OAuth2 both give access to the whole account. Nextcloud has no way to limit them to files.

### OxiCloud

People confirm a code on their OxiCloud page, or paste an app password with the scope `oxicloud:files:rw`. OxiCloud has no OAuth2 clients. Inkspace cannot revoke a pasted app password: delete it in OxiCloud after disconnecting.

Tested with Nextcloud 35.0.4 and OxiCloud 0.10.1.
