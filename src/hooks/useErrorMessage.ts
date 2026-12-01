import { useCallback, useState } from 'react';
import { isFrontendError, type FrontendError } from '../types';

/**
 * エラー発生時のメッセージ出力をまとめたカスタムフック。
 * key（どの操作で発生したか）ごとにエラーを保持し、該当箇所の近くに直接表示する
 * （ホバー表示はしない。対象の操作は呼び出し側でerrors[key]の有無を見て非活性化する）。
 */
export function useErrorMessage() {
  const [errors, setErrors] = useState<Record<string, FrontendError>>({});

  const handleError = useCallback((key: string, error: unknown) => {
    const fe: FrontendError = isFrontendError(error)
      ? error
      : { id: 'EC9999', name: 'UnknownError', message: '予期しないエラーが発生しました' };
    setErrors((prev) => ({ ...prev, [key]: fe }));
  }, []);

  const clearError = useCallback((key: string) => {
    setErrors((prev) => {
      if (!(key in prev)) return prev;
      const next = { ...prev };
      delete next[key];
      return next;
    });
  }, []);

  return { errors, handleError, clearError };
}
