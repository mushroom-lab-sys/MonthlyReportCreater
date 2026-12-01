import { useCallback, useState } from 'react';
import type { EditRule, EditRuleDetail, Template } from '../types';

function newId(): string {
  return crypto.randomUUID();
}

/**
 * S02テンプレート編集画面のロジック。S03のドラフトにさらに入れ子になった、
 * このモーダルだけで閉じたローカルな編集状態を持つ（保存時にS03のドラフトへ反映される）。
 */
export function useEditRuleView(initial: Template | null) {
  const [templatePath, setTemplatePath] = useState(initial?.templatePath ?? '');
  const [previewEnabled, setPreviewEnabled] = useState(initial?.previewEnabled ?? false);
  const [rules, setRules] = useState<EditRule[]>(initial?.editRules ?? []);
  const [editingRuleId, setEditingRuleId] = useState<string | null>(null);
  const [itemName, setItemName] = useState('');
  const [sheetName, setSheetName] = useState('Sheet1');
  const [cell, setCell] = useState('');
  const [detailType, setDetailType] = useState<EditRuleDetail['type']>('MonthStart');
  const [day, setDay] = useState(1);
  const [text, setText] = useState('');

  const resetForm = useCallback(() => {
    setEditingRuleId(null);
    setItemName('');
    setSheetName('Sheet1');
    setCell('');
    setDetailType('MonthStart');
    setDay(1);
    setText('');
  }, []);

  const startEditRule = useCallback((rule: EditRule) => {
    setEditingRuleId(rule.id);
    setItemName(rule.itemName);
    setSheetName(rule.sheetName || 'Sheet1');
    setCell(rule.cell);
    setDetailType(rule.detail.type);
    setDay(rule.detail.type === 'DayOfMonth' ? rule.detail.day : 1);
    setText(rule.detail.type === 'FixedText' ? rule.detail.text : '');
  }, []);

  const buildDetail = useCallback((): EditRuleDetail => {
    switch (detailType) {
      case 'DayOfMonth':
        return { type: 'DayOfMonth', day };
      case 'FixedText':
        return { type: 'FixedText', text };
      default:
        return { type: detailType };
    }
  }, [detailType, day, text]);

  const isRuleFormValid =
    itemName.trim() !== '' &&
    sheetName.trim() !== '' &&
    cell.trim() !== '' &&
    /^[A-Za-z]+[0-9]+$/.test(cell.trim()) &&
    (detailType !== 'DayOfMonth' || (day >= 1 && day <= 31)) &&
    (detailType !== 'FixedText' || text.trim() !== '');

  const confirmRule = useCallback(() => {
    if (!isRuleFormValid) return;
    const detail = buildDetail();
    if (editingRuleId) {
      setRules((prev) =>
        prev.map((r) => (r.id === editingRuleId ? { ...r, itemName, sheetName, cell, detail } : r))
      );
    } else {
      setRules((prev) => [...prev, { id: newId(), itemName, sheetName, cell, detail }]);
    }
    resetForm();
  }, [isRuleFormValid, editingRuleId, itemName, sheetName, cell, buildDetail, resetForm]);

  const deleteRule = useCallback((id: string) => {
    setRules((prev) => prev.filter((r) => r.id !== id));
  }, []);

  const isTemplateValid =
    templatePath !== '' && (templatePath.toLowerCase().endsWith('.xlsx') || templatePath.toLowerCase().endsWith('.xls'));

  const buildTemplate = useCallback(
    (): Template => ({
      id: initial?.id ?? newId(),
      templatePath,
      editRules: rules,
      previewEnabled,
    }),
    [initial, templatePath, rules, previewEnabled]
  );

  return {
    templatePath,
    setTemplatePath,
    previewEnabled,
    setPreviewEnabled,
    rules,
    editingRuleId,
    itemName,
    setItemName,
    sheetName,
    setSheetName,
    cell,
    setCell,
    detailType,
    setDetailType,
    day,
    setDay,
    text,
    setText,
    isRuleFormValid,
    isTemplateValid,
    startEditRule,
    confirmRule,
    deleteRule,
    resetForm,
    buildTemplate,
  };
}
