import { useMainView } from '../hooks/useMainView';
import { Spinner } from './Spinner';
import { ErrorText } from './ErrorText';
import { SettingView } from './SettingView';
import { FreeTextInputView } from './FreeTextInputView';
import { PreviewConfirmView } from './PreviewConfirmView';

const MONTH_LABELS: Record<string, string> = {
  previous: '先月',
  current: '今月',
  next: '来月',
  custom: 'カスタム',
};

export function MainView() {
  const v = useMainView();

  return (
    <div className="mx-auto flex min-h-screen max-w-xl flex-col gap-6 p-8">
      <header className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-slate-800">MonthlyReportCreater</h1>
        <button
          onClick={v.openSettings}
          className="rounded-lg border border-slate-300 px-3 py-1.5 text-sm text-slate-600 transition hover:bg-slate-100"
        >
          設定
        </button>
      </header>

      <section className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
        <label className="mb-1 block text-sm font-medium text-slate-700">基準月</label>
        <select
          value={v.monthKind}
          onChange={(e) => v.setMonthKind(e.target.value as typeof v.monthKind)}
          className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-400 focus:outline-none"
        >
          {Object.entries(MONTH_LABELS).map(([key, label]) => (
            <option key={key} value={key}>
              {label}
            </option>
          ))}
        </select>

        {v.monthKind === 'custom' && (
          <div className="mt-3 flex gap-3">
            <div className="flex-1">
              <label className="mb-1 block text-xs text-slate-500">年</label>
              <input
                type="number"
                value={v.customYear}
                onChange={(e) => v.setCustomYear(Number(e.target.value))}
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-400 focus:outline-none"
              />
            </div>
            <div className="flex-1">
              <label className="mb-1 block text-xs text-slate-500">月</label>
              <input
                type="number"
                min={1}
                max={12}
                value={v.customMonth}
                onChange={(e) => v.setCustomMonth(Number(e.target.value))}
                className="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm focus:border-indigo-400 focus:outline-none"
              />
            </div>
          </div>
        )}

        <div className="mt-5 rounded-lg bg-slate-50 p-3 text-sm text-slate-600">
          <div>
            生成ZIPファイル名: <span className="font-medium text-slate-800">{v.zipFileName || '-'}</span>
          </div>
        </div>

        <button
          onClick={v.execute}
          disabled={!v.canExecute || v.isRunning}
          className="mt-5 w-full rounded-lg bg-indigo-600 px-4 py-2.5 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:cursor-not-allowed disabled:bg-slate-300"
        >
          実行
        </button>
        <ErrorText error={v.errors['execute']} />

        {v.isRunning && (
          <div className="mt-3">
            <Spinner label="作成中..." />
          </div>
        )}
        {v.status && <p className="mt-3 text-sm text-emerald-600">{v.status}</p>}
        <ErrorText error={v.errors['load']} />
      </section>

      {v.settingOpen && <SettingView onClose={v.closeSettings} />}
      {v.freeTextOpen && (
        <FreeTextInputView
          targets={v.freeTextTargets}
          onConfirm={v.confirmFreeTextInput}
          onCancel={v.cancelFreeTextInput}
        />
      )}
      {v.pending && (
        <PreviewConfirmView onConfirm={v.confirmPreview} onCancel={v.cancelPreview} isRunning={v.isRunning} />
      )}
    </div>
  );
}
