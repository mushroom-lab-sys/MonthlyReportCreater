import { useState } from 'react';
import type { FreeTextTarget } from '../hooks/useMainView';

/** S04 自由文字列入力画面。実行の都度、自由文字列の編集ルールへ渡す値を入力する。 */
export function FreeTextInputView({
  targets,
  onConfirm,
  onCancel,
}: {
  targets: FreeTextTarget[];
  onConfirm: (values: Record<string, string>) => void;
  onCancel: () => void;
}) {
  const [values, setValues] = useState<Record<string, string>>(
    Object.fromEntries(targets.map((t) => [t.ruleId, '']))
  );

  const isValid = targets.every((t) => (values[t.ruleId] ?? '').trim() !== '');

  return (
    <div className="fixed inset-0 z-30 flex items-center justify-center bg-black/30 p-4">
      <div className="max-h-[90vh] w-full max-w-md overflow-y-auto rounded-2xl bg-white p-6 shadow-xl">
        <h2 className="mb-1 text-lg font-semibold text-slate-800">自由文字列の入力</h2>
        <p className="mb-4 text-xs text-slate-500">今回の実行でのみ使用し、保存はされません。</p>

        <div className="space-y-3">
          {targets.map((t) => (
            <div key={t.ruleId}>
              <label className="mb-1 block text-sm font-medium text-slate-700">{t.itemName}</label>
              <textarea
                value={values[t.ruleId] ?? ''}
                onChange={(e) => setValues((prev) => ({ ...prev, [t.ruleId]: e.target.value }))}
                rows={3}
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
            </div>
          ))}
        </div>

        <div className="mt-6 flex justify-end gap-2">
          <button onClick={onCancel} className="rounded-lg border border-slate-300 px-4 py-2 text-sm text-slate-600 hover:bg-slate-100">
            キャンセル
          </button>
          <button
            onClick={() => onConfirm(values)}
            disabled={!isValid}
            className="rounded-lg bg-indigo-600 px-4 py-2 text-sm text-white hover:bg-indigo-500 disabled:cursor-not-allowed disabled:bg-slate-300"
          >
            実行
          </button>
        </div>
      </div>
    </div>
  );
}
