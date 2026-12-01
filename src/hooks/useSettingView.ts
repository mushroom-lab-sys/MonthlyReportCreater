import { useCallback, useEffect, useState } from 'react';
import * as api from '../api';
import type { SettingProfile, Template } from '../types';
import { useErrorMessage } from './useErrorMessage';

export type EditRuleTarget = { template: Template | null } | null;

/**
 * S03設定画面のロジック。プロファイル名・出力先・テンプレート一覧などは
 * フロント側のドラフト（draft）として保持し、save()でのみバックエンドへ反映する。
 * プロファイル一覧の切替・複製・削除・新規作成はドラフトと独立して即時に反映する。
 */
export function useSettingView(onClose: () => void) {
  const [profiles, setProfiles] = useState<SettingProfile[]>([]);
  const [currentId, setCurrentId] = useState('');
  const [draft, setDraft] = useState<SettingProfile | null>(null);
  const [editRuleTarget, setEditRuleTarget] = useState<EditRuleTarget>(null);
  const { errors, handleError, clearError } = useErrorMessage();

  const reload = useCallback(async () => {
    try {
      const [all, current] = await Promise.all([api.getAllSettings(), api.getCurrentSetting()]);
      setProfiles(all);
      setCurrentId(current.id);
      setDraft(current);
      clearError('load');
    } catch (e) {
      handleError('load', e);
    }
  }, [handleError, clearError]);

  useEffect(() => {
    reload();
  }, [reload]);

  const updateDraft = useCallback((patch: Partial<SettingProfile>) => {
    setDraft((prev) => (prev ? { ...prev, ...patch } : prev));
  }, []);

  const openAddTemplate = useCallback(() => setEditRuleTarget({ template: null }), []);
  const openEditTemplate = useCallback((template: Template) => setEditRuleTarget({ template }), []);
  const closeEditRule = useCallback(() => setEditRuleTarget(null), []);

  const saveTemplate = useCallback((template: Template) => {
    setDraft((prev) => {
      if (!prev) return prev;
      const exists = prev.templates.some((t) => t.id === template.id);
      const templates = exists
        ? prev.templates.map((t) => (t.id === template.id ? template : t))
        : [...prev.templates, template];
      return { ...prev, templates };
    });
    setEditRuleTarget(null);
  }, []);

  const deleteTemplate = useCallback((id: string) => {
    setDraft((prev) => (prev ? { ...prev, templates: prev.templates.filter((t) => t.id !== id) } : prev));
  }, []);

  const save = useCallback(async () => {
    if (!draft) return;
    clearError('save');
    try {
      await api.updateSetting(draft);
      onClose();
    } catch (e) {
      handleError('save', e);
    }
  }, [draft, onClose, handleError, clearError]);

  const cancel = useCallback(() => onClose(), [onClose]);

  const switchProfile = useCallback(
    async (id: string) => {
      clearError('switch');
      try {
        await api.switchSetting(id);
        await reload();
      } catch (e) {
        handleError('switch', e);
      }
    },
    [reload, handleError, clearError]
  );

  const duplicateProfile = useCallback(
    async (id: string) => {
      clearError('duplicate');
      try {
        await api.copySetting(id);
        await reload();
      } catch (e) {
        handleError('duplicate', e);
      }
    },
    [reload, handleError, clearError]
  );

  const deleteProfile = useCallback(
    async (id: string) => {
      clearError('delete');
      try {
        await api.deleteSetting(id);
        await reload();
      } catch (e) {
        handleError('delete', e);
      }
    },
    [reload, handleError, clearError]
  );

  const createProfile = useCallback(async () => {
    clearError('create');
    try {
      await api.registSetting();
      await reload();
    } catch (e) {
      handleError('create', e);
    }
  }, [reload, handleError, clearError]);

  return {
    profiles,
    currentId,
    draft,
    updateDraft,
    editRuleTarget,
    openAddTemplate,
    openEditTemplate,
    closeEditRule,
    saveTemplate,
    deleteTemplate,
    save,
    cancel,
    switchProfile,
    duplicateProfile,
    deleteProfile,
    createProfile,
    errors,
  };
}
