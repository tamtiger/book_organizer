import { S } from "./strings";

export function formatBytes(n: number): string {
  let v = n;
  let i = 0;
  while (v >= 1024 && i < S.units.length - 1) {
    v /= 1024;
    i += 1;
  }
  const digits = i === 0 || v >= 100 ? 0 : v >= 10 ? 1 : 2;
  return `${v.toLocaleString("vi-VN", { minimumFractionDigits: 0, maximumFractionDigits: digits })} ${S.units[i]}`;
}

export function formatDate(secs: number): string {
  return new Date(secs * 1000).toLocaleString("vi-VN");
}

export function baseName(path: string): string {
  const i = Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"));
  return i >= 0 ? path.slice(i + 1) : path;
}

/** The folder of `path`, without the file name. */
export function dirName(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"), 0));
}

/** A long folder keeps its last three levels, which tell one book's place from another's. */
export function shortFolder(folder: string): string {
  const parts = folder.split(/[\\/]/).filter(Boolean);
  return parts.length <= 4 ? folder : `…\\${parts.slice(-3).join("\\")}`;
}
