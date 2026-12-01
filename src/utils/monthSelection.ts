import type { SelectedMonth } from '../types';

function shiftMonth(year: number, month: number, delta: number) {
  const zeroBased = month - 1 + delta;
  const newYear = year + Math.floor(zeroBased / 12);
  const newMonth = ((zeroBased % 12) + 12) % 12 + 1;
  return { year: newYear, month: newMonth };
}

/** 基準月選択から、実際の対象年月を求める（Rust側 resolve_year_month と同じロジック）。 */
export function resolveYearMonth(selected: SelectedMonth): { year: number; month: number } {
  const today = new Date();
  const baseYear = today.getFullYear();
  const baseMonth = today.getMonth() + 1;

  switch (selected.type) {
    case 'current':
      return { year: baseYear, month: baseMonth };
    case 'previous':
      return shiftMonth(baseYear, baseMonth, -1);
    case 'next':
      return shiftMonth(baseYear, baseMonth, 1);
    case 'custom':
      return { year: selected.year, month: selected.month };
  }
}

export function applyZipFileNameTemplate(template: string, selected: SelectedMonth): string {
  const { month } = resolveYearMonth(selected);
  const name = template.replaceAll('{M}', String(month));
  return name.toLowerCase().endsWith('.zip') ? name : `${name}.zip`;
}

export function applyZipPasswordTemplate(template: string, selected: SelectedMonth): string {
  const { year, month } = resolveYearMonth(selected);
  const yyyyMM = `${year}${String(month).padStart(2, '0')}`;
  return template.replaceAll('{yyyyMM}', yyyyMM);
}
