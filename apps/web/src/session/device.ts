// Names this browser when somebody signs in, so that strangers who guess the password lock only
// themselves out. It opens nothing, and stays after signing out.

const keyOf = (username: string) => `inkspace.device.${username.toLowerCase()}`;

export function readDevice(username: string): string | undefined {
  return localStorage.getItem(keyOf(username)) ?? undefined;
}

export function storeDevice(username: string, device: string): void {
  localStorage.setItem(keyOf(username), device);
}
