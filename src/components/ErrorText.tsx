import type { FrontendError } from '../types';

/** エラーメッセージを該当箇所の直下に表示する共通コンポーネント（ホバー表示はしない）。 */
export function ErrorText({ error }: { error?: FrontendError }) {
  if (!error) return null;
  return (
    <p className="mt-1 text-xs text-rose-600" data-error-id={error.id}>
      {error.message}
    </p>
  );
}
