/** 生成後・ZIP圧縮前のプレビュー確認画面。プレビュー対象のテンプレートが開かれた状態で表示する。 */
export function PreviewConfirmView({
  onConfirm,
  onCancel,
  isRunning,
}: {
  onConfirm: () => void;
  onCancel: () => void;
  isRunning: boolean;
}) {
  return (
    <div className="fixed inset-0 z-30 flex items-center justify-center bg-black/30 p-4">
      <div className="w-full max-w-md rounded-2xl bg-white p-6 shadow-xl">
        <h2 className="mb-2 text-lg font-semibold text-slate-800">プレビューの確認</h2>
        <p className="text-sm text-slate-600">
          プレビュー対象のファイルを開きました。内容に問題がなければ「完了」でZIPを作成します。問題があれば「取消」で中断できます（生成した中間ファイルは削除されます）。
        </p>
        <div className="mt-6 flex justify-end gap-2">
          <button
            onClick={onCancel}
            disabled={isRunning}
            className="rounded-lg border border-slate-300 px-4 py-2 text-sm text-slate-600 hover:bg-slate-100 disabled:cursor-not-allowed disabled:opacity-50"
          >
            取消
          </button>
          <button
            onClick={onConfirm}
            disabled={isRunning}
            className="rounded-lg bg-indigo-600 px-4 py-2 text-sm text-white hover:bg-indigo-500 disabled:cursor-not-allowed disabled:bg-slate-300"
          >
            完了
          </button>
        </div>
      </div>
    </div>
  );
}
