import { open } from '@tauri-apps/plugin-dialog';
import { useSettingView } from '../hooks/useSettingView';
import { EditRuleView } from './EditRuleView';
import { ErrorText } from './ErrorText';
import type { Template } from '../types';

export function SettingView({ onClose }: { onClose: () => void }) {
  const v = useSettingView(onClose);

  if (!v.draft) {
    return (
      <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/30">
        <div className="rounded-2xl bg-white p-6 text-sm text-slate-500 shadow-xl">読み込み中...</div>
      </div>
    );
  }

  const selectOutputFolder = async () => {
    const dir = await open({ directory: true });
    if (typeof dir === 'string') {
      v.updateDraft({ outputFolder: dir });
    }
  };

  const templateLabel = (t: Template) => {
    const name = t.templatePath.split(/[\\/]/).pop() || t.templatePath || '(未設定)';
    return `${name}（ルール${t.editRules.length}件）`;
  };

  return (
    <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/30 p-4">
      <div className="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-2xl bg-white p-6 shadow-xl">
        <h2 className="mb-4 text-lg font-semibold text-slate-800">設定</h2>

        <label className="mb-1 block text-sm font-medium text-slate-700">プロファイル名</label>
        <input
          value={v.draft.name}
          onChange={(e) => v.updateDraft({ name: e.target.value })}
          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
        />

        <label className="mb-1 mt-4 block text-sm font-medium text-slate-700">出力フォルダ</label>
        <div className="flex gap-2">
          <input
            readOnly
            value={v.draft.outputFolder}
            placeholder="未設定"
            className="flex-1 rounded-lg border border-slate-300 bg-slate-50 px-3 py-2 text-sm text-slate-600"
          />
          <button
            onClick={selectOutputFolder}
            className="rounded-lg border border-slate-300 px-3 py-2 text-sm text-slate-600 hover:bg-slate-100"
          >
            選択
          </button>
        </div>

        <div className="mt-4 grid grid-cols-2 gap-3">
          <div>
            <label className="mb-1 block text-sm font-medium text-slate-700">ZIPファイル名テンプレート</label>
            <input
              value={v.draft.zipFileNameTemplate}
              onChange={(e) => v.updateDraft({ zipFileNameTemplate: e.target.value })}
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
          <div>
            <label className="mb-1 block text-sm font-medium text-slate-700">ZIPパスワードテンプレート</label>
            <input
              value={v.draft.zipPasswordTemplate}
              onChange={(e) => v.updateDraft({ zipPasswordTemplate: e.target.value })}
              className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
            />
          </div>
        </div>

        <div className="mt-5 flex items-center justify-between">
          <h3 className="text-sm font-medium text-slate-700">テンプレート一覧</h3>
          <button onClick={v.openAddTemplate} className="text-sm text-indigo-600 hover:underline">
            ＋ テンプレート追加
          </button>
        </div>
        <ul className="mt-2 divide-y divide-slate-100 rounded-lg border border-slate-200">
          {v.draft.templates.length === 0 && <li className="p-3 text-sm text-slate-400">未登録</li>}
          {v.draft.templates.map((t) => (
            <li key={t.id} className="flex items-center justify-between p-3 text-sm">
              <span>{templateLabel(t)}</span>
              <span className="flex gap-2">
                <button onClick={() => v.openEditTemplate(t)} className="text-indigo-600 hover:underline">
                  編集
                </button>
                <button onClick={() => v.deleteTemplate(t.id)} className="text-rose-600 hover:underline">
                  削除
                </button>
              </span>
            </li>
          ))}
        </ul>

        <div className="mt-6 flex items-center justify-between">
          <h3 className="text-sm font-medium text-slate-700">設定プロファイル一覧</h3>
          <button onClick={v.createProfile} className="text-sm text-indigo-600 hover:underline">
            ＋ 新規作成
          </button>
        </div>
        <ErrorText error={v.errors['create']} />
        <ul className="mt-2 divide-y divide-slate-100 rounded-lg border border-slate-200">
          {v.profiles.map((p) => (
            <li key={p.id} className="flex items-center justify-between p-3 text-sm">
              <span className={p.id === v.currentId ? 'font-medium text-indigo-700' : 'text-slate-700'}>
                {p.name}
                <span className="ml-2 text-xs text-slate-400">{p.updatedAt.slice(0, 10)}</span>
              </span>
              <span className="flex gap-2">
                <button onClick={() => v.switchProfile(p.id)} className="text-indigo-600 hover:underline">
                  切替
                </button>
                <button onClick={() => v.duplicateProfile(p.id)} className="text-indigo-600 hover:underline">
                  複製
                </button>
                <button
                  onClick={() => v.deleteProfile(p.id)}
                  disabled={v.profiles.length <= 1}
                  className="text-rose-600 hover:underline disabled:cursor-not-allowed disabled:text-slate-300"
                >
                  削除
                </button>
              </span>
            </li>
          ))}
        </ul>
        <ErrorText error={v.errors['switch']} />
        <ErrorText error={v.errors['duplicate']} />
        <ErrorText error={v.errors['delete']} />

        <div className="mt-6 flex justify-end gap-2">
          <button onClick={v.cancel} className="rounded-lg border border-slate-300 px-4 py-2 text-sm text-slate-600 hover:bg-slate-100">
            キャンセル
          </button>
          <button onClick={v.save} className="rounded-lg bg-indigo-600 px-4 py-2 text-sm text-white hover:bg-indigo-500">
            保存（確定）
          </button>
        </div>
        <ErrorText error={v.errors['save']} />
      </div>

      {v.editRuleTarget && (
        <EditRuleView initial={v.editRuleTarget.template} onSave={v.saveTemplate} onCancel={v.closeEditRule} />
      )}
    </div>
  );
}
