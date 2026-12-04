import { expect, it } from 'vitest';
import { existsSync, readFileSync } from 'node:fs';

const css = readFileSync(new URL('./styles.css', import.meta.url), 'utf8');
const rule = (selector: string) => {
  const start = css.indexOf(selector + '{');
  expect(start, `missing ${selector} rule`).toBeGreaterThanOrEqual(0);
  return css.slice(start + selector.length + 1, css.indexOf('}', start));
};
const token = (block: string, name: string) => {
  const value = block.match(new RegExp(`(?:^|[\\s;{])${name}:\\s*(#[0-9A-Fa-f]{6})`))?.[1];
  expect(value, `missing ${name}`).toBeDefined();
  return value!;
};
const luminance = (hex: string) => {
  const channels = [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map(v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
};
const contrast = (a: string, b: string) => {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
};

it('s307_2_ac2_uses_drift_label_button_styles_and_contrast_in_both_schemes', () => {
  expect(rule('.eyebrow')).toContain('var(--kit-font-mono)');
  expect(rule('.eyebrow')).toContain('color:var(--kit-muted)');
  expect(rule('button.pri')).toContain('background:var(--kit-accent)');
  expect(rule('button.pri')).toContain('color:var(--kit-accent-ink)');
  expect(rule('button.quiet')).toContain('color:var(--kit-accent)');
  const light = css.slice(css.indexOf(':root {'), css.indexOf('}', css.indexOf(':root {')));
  const dark = css.slice(css.indexOf('@media (prefers-color-scheme:dark)'));
  for (const scheme of [light, dark]) {
    const paper = token(scheme, '--kit-paper');
    const surface = token(scheme, '--kit-surface');
    const muted = token(scheme, '--kit-muted');
    const ink = token(scheme, '--kit-ink');
    const accent = token(scheme, '--kit-accent');
    const accentInk = token(scheme, '--kit-accent-ink');
    expect(contrast(ink, surface)).toBeGreaterThanOrEqual(4.5); // F-LOOK-1: default button text
    expect(contrast(muted, paper)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(accentInk, accent)).toBeGreaterThanOrEqual(4.5);
    expect(contrast(accent, surface)).toBeGreaterThanOrEqual(4.5);
  }
  expect(token(dark, '--kit-border')).toBe('#2A2F47');
});

it('s326_2_ac1_parses_a_token_with_space_after_colon', () => {
  expect(token('--kit-surface: #FFFFFF;', '--kit-surface')).toBe('#FFFFFF');
  expect(token('--kit-accent-ink:#000000; --kit-ink: #FFFFFF;', '--kit-ink')).toBe('#FFFFFF');
});

it('s326_3_ac1_bundles_the_eyebrow_mono_face', () => {
  expect(css).toMatch(/font-family:\s*'Space Mono';\s*src:\s*url\('\.\/fonts\/SpaceMono-Regular\.ttf'\)/);
  expect(rule(':root ')).toContain("--kit-font-mono:'Space Mono',");
  expect(existsSync(new URL('./fonts/SpaceMono-Regular.ttf', import.meta.url))).toBe(true);
  expect(rule('.eyebrow')).toContain('font:400');
});
