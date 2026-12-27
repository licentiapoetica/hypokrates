// @vitest-environment happy-dom

import { describe, expect, it } from 'vitest';

import { applyCustomTheme, applyQuickCss, applyTheme, resolveTheme } from './theme';

describe('resolveTheme', () => {
  it.each([
    ['system', false, 'light'],
    ['system', true, 'dark'],
    ['light', true, 'light'],
    ['dark', false, 'dark'],
  ] as const)('resolves %s with system dark %s as %s', (mode, systemPrefersDark, expected) => {
    expect(resolveTheme(mode, systemPrefersDark)).toBe(expected);
  });
});

describe('applyTheme', () => {
  it.each([
    ['light', true, 'light'],
    ['dark', false, 'dark'],
  ] as const)('sets data-theme for %s with system dark %s', (mode, systemPrefersDark, expected) => {
    applyTheme(mode, systemPrefersDark);
    expect(document.documentElement.dataset.theme).toBe(expected);
  });
});

describe('custom CSS', () => {
  it.each([
    ['theme', applyCustomTheme, 'hypokrates-custom-theme'],
    ['quick CSS', applyQuickCss, 'hypokrates-quick-css'],
  ] as const)('leaves the %s sheet alone when the CSS is unchanged', (_, apply, id) => {
    apply('body { color: red; }');
    const text = document.getElementById(id)?.firstChild;
    apply('body { color: red; }');
    expect(document.getElementById(id)?.firstChild).toBe(text);
    apply('');
  });
});
