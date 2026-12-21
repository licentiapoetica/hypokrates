import { withResolvedMime } from '#lib/platform/files.js';

export class ShareInbox {
  text = $state('');
  #files = $state.raw<File[]>([]);

  get pending(): boolean {
    return this.text !== '' || this.#files.length > 0;
  }

  get fileCount(): number {
    return this.#files.length;
  }

  accept(text: string, files: readonly File[]): void {
    this.text = [this.text, text].filter((part) => part !== '').join('\n');
    this.#files = [...this.#files, ...files];
  }

  files(): File[] {
    return this.#files.map(withResolvedMime);
  }

  clear(): void {
    this.text = '';
    this.#files = [];
  }
}
