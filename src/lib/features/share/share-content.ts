interface ProseMirrorDoc {
  type: 'doc';
  content: unknown[];
}

function paragraphs(text: string): unknown[] {
  return text.split('\n').map((line) => ({
    type: 'paragraph',
    ...(line === '' ? {} : { content: [{ type: 'text', text: line }] }),
  }));
}

export function plainTextDoc(text: string): ProseMirrorDoc {
  return { type: 'doc', content: paragraphs(text) };
}

export function appendPlainText(doc: unknown, text: string): ProseMirrorDoc {
  if (text === '') return isDoc(doc) ? doc : plainTextDoc('');
  if (!isDoc(doc)) return plainTextDoc(text);
  return { type: 'doc', content: [...doc.content, ...paragraphs(text)] };
}

function isDoc(value: unknown): value is ProseMirrorDoc {
  return (
    typeof value === 'object' &&
    value !== null &&
    (value as { type?: unknown }).type === 'doc' &&
    Array.isArray((value as { content?: unknown }).content)
  );
}
