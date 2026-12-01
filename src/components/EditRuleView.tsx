import { open } from '@tauri-apps/plugin-dialog';
import { useEditRuleView } from '../hooks/useEditRuleView';
import type { Template } from '../types';

const DETAIL_LABELS: Record<string, string> = {
  MonthStart: '月初日',
  MonthEnd: '月末日',
  DayOfMonth: '毎月○日',
  FixedText: '固定文字列',
  FreeText: '自由文字列',
};

function describeDetail(rule: { detail: { type: string; day?: number; text?: string } }) {
  const label = DETAIL_LABELS[rule.detail.type] ?? rule.detail.type;
  if (rule.detail.type === 'DayOfMonth') return `${label}（${rule.detail.day}日）`;
  // 一覧表示は1行に収めるため、改行は区切り記号に置き換えて表示する（保存される値自体は変えない）
  if (rule.detail.type === 'FixedText') return `${label}（${(rule.detail.text ?? '').replaceAll('\n', ' ↵ ')}）`;
  if (rule.detail.type === 'FreeText') return `${label}（実行時に入力）`;
  return label;
}

export function EditRuleView({
  initial,
  onSave,
  onCancel,
}: {
  initial: Template | null;
  onSave: (template: Template) => void;
  onCancel: () => void;
}) {
  const v = useEditRuleView(initial);

  const selectFile = async () => {
    const path = await open({
      multiple: false,
      filters: [{ name: 'Excel', extensions: ['xlsx', 'xls'] }],
    });
    if (typeof path === 'string') {
      v.setTemplatePath(path);
    }
  };

  return (
    <div className="fixed inset-0 z-20 flex items-center justify-center bg-black/30 p-4">
      <div className="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-2xl bg-white p-6 shadow-xl">
        <h2 className="mb-4 text-lg font-semibold text-slate-800">テンプレート編集</h2>

        <label className="mb-1 block text-sm font-medium text-slate-700">テンプレートファイル</label>
        <div className="flex gap-2">
          <input
            readOnly
            value={v.templatePath}
            placeholder="未選択"
            className="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm text-slate-600"
          />
          <button
            onClick={selectFile}
            className="rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-600 hover:bg-slate-100"
          >
            選択
          </button>
        </div>

        <label className="mt-3 flex items-center gap-2 text-sm text-slate-700">
          <input type="checkbox" checked={v.previewEnabled} onChange={(e) => v.setPreviewEnabled(e.target.checked)} />
          実行時にこのテンプレートの生成結果をプレビューする
        </label>

        <h3 className="mb-2 mt-5 text-sm font-medium text-slate-700">編集ルール一覧</h3>
        <ul className="divide-y divide-slate-100 rounded-lg border border-slate-200">
          {v.rules.length === 0 && <li className="p-3 text-sm text-slate-400">まだ登録されていません</li>}
          {v.rules.map((rule) => (
            <li key={rule.id} className="flex items-center justify-between p-3 text-sm">
              <span>
                <span className="font-medium text-slate-800">{rule.itemName}</span>
                <span className="ml-2 font-mono text-slate-500">
                  {rule.sheetName || 'Sheet1'}!{rule.cell}
                </span>
                <span className="ml-2 text-slate-500">{describeDetail(rule)}</span>
              </span>
              <span className="flex gap-2">
                <button onClick={() => v.startEditRule(rule)} className="text-indigo-600 hover:underline">
                  編集
                </button>
                <button onClick={() => v.deleteRule(rule.id)} className="text-rose-600 hover:underline">
                  削除
                </button>
              </span>
            </li>
          ))}
        </ul>

        <div className="mt-4 rounded-lg bg-slate-50 p-3">
          <input
            value={v.itemName}
            onChange={(e) => v.setItemName(e.target.value)}
            placeholder="項目名（例: 提出日）"
            className="mb-2 w-full rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
          />
          <div className="flex gap-2">
            <input
              value={v.sheetName}
              onChange={(e) => v.setSheetName(e.target.value)}
              placeholder="シート名"
              className="w-24 rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
            />
            <input
              value={v.cell}
              onChange={(e) => v.setCell(e.target.value)}
              placeholder="セル（例: A1）"
              className="w-28 rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
            />
            <select
              value={v.detailType}
              onChange={(e) => v.setDetailType(e.target.value as typeof v.detailType)}
              className="flex-1 rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
            >
              {Object.entries(DETAIL_LABELS).map(([key, label]) => (
                <option key={key} value={key}>
                  {label}
                </option>
              ))}
            </select>
          </div>
          {v.detailType === 'DayOfMonth' && (
            <input
              type="number"
              min={1}
              max={31}
              value={v.day}
              onChange={(e) => v.setDay(Number(e.target.value))}
              className="mt-2 w-24 rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
            />
          )}
          {v.detailType === 'FixedText' && (
            <textarea
              value={v.text}
              onChange={(e) => v.setText(e.target.value)}
              placeholder="固定文字列"
              rows={3}
              className="mt-2 w-full rounded-lg border border-slate-300 px-2 py-1.5 text-sm"
            />
          )}
          {v.detailType === 'FreeText' && (
            <p className="mt-2 text-xs text-slate-500">値はここでは入力しません。実行の都度、入力画面で入力します。</p>
          )}
          <button
            onClick={v.confirmRule}
            disabled={!v.isRuleFormValid}
            className="mt-2 w-full rounded-lg bg-slate-700 px-3 py-1.5 text-sm text-white hover:bg-slate-600 disabled:cursor-not-allowed disabled:bg-slate-300"
          >
            {v.editingRuleId ? '更新' : '追加'}
          </button>
        </div>

        <div className="mt-6 flex justify-end gap-2">
          <button onClick={onCancel} className="rounded-lg border border-slate-300 px-4 py-2 text-sm text-slate-600 hover:bg-slate-100">
            キャンセル
          </button>
          <button
            onClick={() => onSave(v.buildTemplate())}
            disabled={!v.isTemplateValid}
            className="rounded-lg bg-indigo-600 px-4 py-2 text-sm text-white hover:bg-indigo-500 disabled:cursor-not-allowed disabled:bg-slate-300"
          >
            保存（確定）
          </button>
        </div>
      </div>
    </div>
  );
}
