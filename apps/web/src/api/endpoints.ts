const API = {
  sources: "/api/sources",
  entries: (source: string) => `/api/sources/${encodeURIComponent(source)}/entries`,
  content: (source: string) => `/api/sources/${encodeURIComponent(source)}/content`,
  documents: "/api/documents",
  links: "/api/links",
  servers: "/api/servers",
  connections: "/api/connections",
  connection: (id: string) => `/api/connections/${encodeURIComponent(id)}`,
  startSignIn: "/api/connections/sign-in",
  pollSignIn: "/api/connections/sign-in/poll",
  finishSignIn: "/api/connections/sign-in/finish",
  edits: "/api/edits",
  edit: (id: string) => `/api/edits/${encodeURIComponent(id)}`,
  resolveEdit: (id: string) => `/api/edits/${encodeURIComponent(id)}/resolve`,
  /** Where RSAuth's routes are mounted. */
  accounts: (route: string) => `/api${route}`,
};

export default API;
