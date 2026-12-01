import { useCallback, useEffect, useMemo, useState } from 'react';
import * as api from '../api';
import type { SelectedMonth, SettingProfile } from '../types';
import { applyZipFileNameTemplate, applyZipPasswordTemplate } from '../utils/monthSelection';
import { useErrorMessage } from './useErrorMessage';

export interface FreeTextTarget {
  ruleId: string;
  itemName: string;
}

export function useMainView() {
  const [profile, setProfile] = useState<SettingProfile | null>(null);
  const [monthKind, setMonthKind] = useState<SelectedMonth['type']>('current');
  const [customYear, setCustomYear] = useState(new Date().getFullYear());
  const [customMonth, setCustomMonth] = useState(new Date().getMonth() + 1);
  const [settingOpen, setSettingOpen] = useState(false);
  const [freeTextOpen, setFreeTextOpen] = useState(false);
  // 生成済み・確定待ちのファイル（プレビュー確認中）。nullなら確認待ちの状態ではない
  const [pending, setPending] = useState<{ paths: string[]; previewPaths: string[] } | null>(null);
  const [status, setStatus] = useState('');
  const [isRunning, setIsRunning] = useState(false);
  const { errors, handleError, clearError } = useErrorMessage();

  const reload = useCallback(async () => {
    try {
      const p = await api.getCurrentSetting();
      setProfile(p);
      clearError('load');
    } catch (e) {
      handleError('load', e);
    }
  }, [handleError, clearError]);

  useEffect(() => {
    reload();
  }, [reload]);

  const selectedMonth: SelectedMonth =
    monthKind === 'custom' ? { type: 'custom', year: customYear, month: customMonth } : { type: monthKind };

  const zipFileName = profile ? applyZipFileNameTemplate(profile.zipFileNameTemplate, selectedMonth) : '';
  const zipPassword = profile ? applyZipPasswordTemplate(profile.zipPasswordTemplate, selectedMonth) : '';

  const canExecute = !!profile && profile.templates.length > 0 && profile.outputFolder !== '';

  // 機能24: 選択中プロファイルの「自由文字列」ルールを、テンプレートをまたいで全て集める
  const freeTextTargets: FreeTextTarget[] = useMemo(() => {
    if (!profile) return [];
    const targets: FreeTextTarget[] = [];
    for (const template of profile.templates) {
      for (const rule of template.editRules) {
        if (rule.detail.type === 'FreeText') {
          targets.push({ ruleId: rule.id, itemName: rule.itemName });
        }
      }
    }
    return targets;
  }, [profile]);

  // 生成（コピー・編集・プレビューを開く）まで行う。プレビュー対象が無ければそのまま確定する。
  const runGenerate = useCallback(
    async (freeTextValues: Record<string, string>) => {
      if (!profile) return;
      clearError('execute');
      setIsRunning(true);
      setStatus('');
      try {
        const result = await api.generateReport(profile, selectedMonth, zipFileName, freeTextValues);
        if (result.previewPaths.length > 0) {
          // プレビューを確認してもらうため、確定（ZIP圧縮）はここでは行わず待つ
          setPending({ paths: result.paths, previewPaths: result.previewPaths });
          setIsRunning(false);
        } else {
          const outputPath = await api.finalizeReport(result.paths, [], profile.outputFolder, zipFileName, zipPassword);
          setStatus(`作成しました: ${outputPath}`);
          setIsRunning(false);
        }
      } catch (e) {
        handleError('execute', e);
        setIsRunning(false);
      }
    },
    [profile, selectedMonth, zipFileName, zipPassword, handleError, clearError]
  );

  const execute = useCallback(() => {
    if (!profile) return;
    if (freeTextTargets.length > 0) {
      setFreeTextOpen(true);
      return;
    }
    runGenerate({});
  }, [profile, freeTextTargets, runGenerate]);

  const confirmFreeTextInput = useCallback(
    (values: Record<string, string>) => {
      setFreeTextOpen(false);
      runGenerate(values);
    },
    [runGenerate]
  );

  const cancelFreeTextInput = useCallback(() => setFreeTextOpen(false), []);

  // プレビュー確認「完了」: ZIP圧縮・中間ファイル・プレビュー用コピーの削除まで進める
  const confirmPreview = useCallback(async () => {
    if (!profile || !pending) return;
    clearError('execute');
    setIsRunning(true);
    try {
      const outputPath = await api.finalizeReport(
        pending.paths,
        pending.previewPaths,
        profile.outputFolder,
        zipFileName,
        zipPassword
      );
      setStatus(`作成しました: ${outputPath}`);
    } catch (e) {
      handleError('execute', e);
    } finally {
      setPending(null);
      setIsRunning(false);
    }
  }, [profile, pending, zipFileName, zipPassword, handleError, clearError]);

  // プレビュー確認「取消」: 中間ファイル・プレビュー用コピーを削除し、ZIPは作らない
  const cancelPreview = useCallback(async () => {
    if (!pending) return;
    setIsRunning(true);
    try {
      await api.cancelReport(pending.paths, pending.previewPaths);
      setStatus('キャンセルしました');
    } catch (e) {
      handleError('execute', e);
    } finally {
      setPending(null);
      setIsRunning(false);
    }
  }, [pending, handleError]);

  const openSettings = useCallback(() => setSettingOpen(true), []);
  const closeSettings = useCallback(() => {
    setSettingOpen(false);
    reload();
  }, [reload]);

  return {
    profile,
    monthKind,
    setMonthKind,
    customYear,
    setCustomYear,
    customMonth,
    setCustomMonth,
    settingOpen,
    openSettings,
    closeSettings,
    freeTextOpen,
    freeTextTargets,
    confirmFreeTextInput,
    cancelFreeTextInput,
    pending,
    confirmPreview,
    cancelPreview,
    zipFileName,
    zipPassword,
    canExecute,
    execute,
    isRunning,
    status,
    errors,
  };
}
