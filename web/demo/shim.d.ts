declare module "@bjorn3/browser_wasi_shim" {
  export class File { constructor(data: ArrayBuffer | Uint8Array | number[]); data: Uint8Array }
  export class Directory { constructor(contents: Map<string, File | Directory>); contents: Map<string, File | Directory> }
  export class PreopenDirectory { constructor(name: string, contents: Map<string, File | Directory>); dir: Directory }
  export class OpenFile { constructor(file: File) }
  export class ConsoleStdout { static lineBuffered(write: (line: string) => void): ConsoleStdout }
  export class WASI {
    constructor(args: string[], env: string[], fds: unknown[], options?: { debug?: boolean })
    wasiImport: WebAssembly.ModuleImports
    initialize(instance: WebAssembly.Instance): void
  }
}
